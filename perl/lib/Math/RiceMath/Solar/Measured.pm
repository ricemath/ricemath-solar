package Math::RiceMath::Solar::Measured;

use 5.020;
use strict;
use warnings;

use Carp         qw(carp croak);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Solar::FFI;
use Math::RiceMath::Solar::Error;

our $VERSION = 'v0.1.2';

my @site       = qw(latitude longitude elevation pressure temperature atmospheric_refraction);
my @components = qw(ghi dni dhi);
my %outputs    = (
    ineichen_perez  => [@components],
    erbs            => [@components],
    boland          => [@components],
    orgill_hollands => [@components],
    tracker_surface => [qw(surface_tilt surface_azimuth)],
    spa_geocentric  => [
        qw(heliocentric_longitude heliocentric_latitude radius_vector nutation_longitude
            nutation_obliquity true_obliquity apparent_longitude apparent_sidereal_time
            right_ascension declination equation_of_time)
    ],
    solar_position =>
        [qw(hour_angle right_ascension declination elevation_uncorrected elevation zenith azimuth)],
    sun_rise_transit_set  => [qw(transit sunrise sunset)],
    analytic_sun_position => [qw(zenith azimuth)],
    perez_components      => [qw(isotropic circumsolar horizon)],
);

# Functions that take a site record: the record fields follow the two leading inputs.
my %with_site = map { $_ => 1 } qw(solar_position sun_rise_transit_set);

# Names of the real inputs of the table-less functions; others come from the plain table.
my %special_inputs = (
    unix_to_julian_day    => [qw(seconds)],
    spa_geocentric        => [qw(jd delta_t)],
    solar_position        => [ qw(jd delta_t),       @site ],
    sun_rise_transit_set  => [ qw(jd_0h_ut delta_t), @site ],
    analytic_sun_position => [qw(latitude declination hour_angle)],
    perez_components      => [
        qw(surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra airmass_absolute)
    ],
);

sub special_inputs { my ($name) = @_; return $special_inputs{$name} }

# Split one argument into its value and its standard deviation.
sub split_input {
    my ( $name, $arg ) = @_;
    if ( !ref $arg ) {
        croak "Argument $name must be a number or a { value, std_dev } record"
            if !defined $arg || !looks_like_number($arg);
        return ( $arg, 0 );
    }
    croak "Argument $name is a RiceMath Uncertain object: it is not accepted, "
        . 'because converting it would lose correlation; pass { value => ..., std_dev => ... } '
        . 'records for independent inputs'
        if blessed $arg;
    croak "Argument $name must be a number or a { value, std_dev } record" if ref $arg ne 'HASH';
    for my $key (qw(value std_dev)) {
        croak "Argument $name record needs the key $key" if !exists $arg->{$key};
        croak "Argument $name $key must be a number"
            if !defined $arg->{$key} || ref $arg->{$key} || !looks_like_number( $arg->{$key} );
    }
    return ( $arg->{value}, $arg->{std_dev} );
}

sub note_text {
    my ($note) = @_;
    my $text
        = Math::RiceMath::Solar::FFI::platypus()
        ->function( rm_solar_note_text => ['sint32'] => 'string' )
        ->call($note);
    return $text // "note $note";
}

sub function_for {
    my ( $spec, $n, $m ) = @_;
    return $spec->{function} //= Math::RiceMath::Solar::FFI::platypus()->function(
        "$spec->{c_name}_propagate" => [
            "double[$n]",
            "double[$n]",
            'opaque',
            ( $spec->{backtrack} ? ('sint32') : () ),
            "double[$m]",
            "double[$m]",
            "sint32[$m]",
            'double[' . ( $m * $n ) . ']',
            'record(Math::RiceMath::Solar::FFI::Detail)*',
        ] => 'sint32'
    );
}

sub flatten {
    my ( $spec, @args ) = @_;
    if ( $spec->{site} ) {
        croak 'Expected 3 arguments' if @args != 3;
        my $site_hash = pop @args;
        croak 'Expected a hash reference for Site' if ref $site_hash ne 'HASH';
        push @args, map { $site_hash->{$_} } @site;
    }
    return @args;
}

sub call {
    my ( $spec, @args ) = @_;
    my $count = @{ $spec->{inputs} } - ( $spec->{site} ? scalar(@site) - 1 : 0 );
    croak "Expected $count arguments" if @args != $count + ( $spec->{backtrack} ? 1 : 0 );
    my $backtrack = $spec->{backtrack} ? pop @args : ();
    @args = flatten( $spec, @args );
    my @names = @{ $spec->{inputs} };
    my ( @value, @std_dev );
    for my $i ( 0 .. $#names ) {
        my ( $v, $u ) = split_input( $names[$i], $args[$i] );
        push @value,   $v + 0;
        push @std_dev, $u + 0;
    }
    my @out = @{ $spec->{outputs} };
    my ( $n, $m ) = ( scalar @names, scalar @out );
    my ( @out_value, @out_std_dev, @out_note, @out_grad );
    @out_value   = (0) x $m;
    @out_std_dev = (0) x $m;
    @out_note    = (0) x $m;
    @out_grad    = (0) x ( $m * $n );
    my $detail = Math::RiceMath::Solar::FFI::Detail->new;
    my $status
        = function_for( $spec, $n, $m )
        ->call( \@value, \@std_dev, undef, ( $spec->{backtrack} ? ($backtrack) : () ),
        \@out_value, \@out_std_dev, \@out_note, \@out_grad, $detail, );
    Math::RiceMath::Solar::Error->from_detail( $status, $detail )->throw if $status;
    my ( %result, %unavailable, %warned );

    for my $j ( 0 .. $m - 1 ) {
        my $kind = $out_note[$j] & 255;
        my $at   = $out_note[$j] >> 8;
        if ( $kind == 2 ) {
            $unavailable{ $out[$j] } = note_text( $out_note[$j] );
            $result{ $out[$j] }      = undef;
            next;
        }
        if ( $kind == 1 ) {
            my $input = $at ? $names[ $at - 1 ] : undef;
            my $key   = $input // q{};
            carp 'near_limit: '
                . ( defined $input ? "input $input" : 'a seam' )
                . ' is within two standard deviations of a limit or a corner'
                if !$warned{$key}++;
        }
        $result{ $out[$j] } = {
            value    => $out_value[$j],
            std_dev  => $out_std_dev[$j],
            gradient => [ @out_grad[ $j * $n .. $j * $n + $n - 1 ] ],
        };
    }
    if ( $m == 1 ) {
        croak 'unavailable: ' . $unavailable{ $out[0] } if exists $unavailable{ $out[0] };
        return $result{ $out[0] };
    }
    croak 'unavailable: ' . join( q{; }, map {"$_ ($unavailable{$_})"} sort keys %unavailable )
        if keys %unavailable == $m;
    $result{unavailable} = {%unavailable} if %unavailable;
    return \%result;
}

# Make the public function: the plain call stays the plain call unless an argument is a reference.
sub wrap {
    my ( $name, $c_name, $args, $plain ) = @_;
    my @inputs = grep { $_ ne 'backtrack' } @{$args};
    my $site   = $with_site{$name};
    my $spec   = {
        c_name    => $c_name,
        inputs    => $site ? $special_inputs{$name} : \@inputs,
        outputs   => $outputs{$name} // [$name],
        backtrack => scalar( @inputs != @{$args} ),
        site      => $site,
    };
    return sub {
        my @check = $site ? ( @_[ 0, 1 ], ref $_[2] eq 'HASH' ? values %{ $_[2] } : () ) : @_;
        for my $arg (@check) {
            return call( $spec, @_ ) if ref $arg;
        }
        return $plain->(@_);
    };
}

1;
__END__

=encoding utf8

=head1 NAME

Math::RiceMath::Solar::Measured - Internal measured calls for Math::RiceMath::Solar

=head1 DESCRIPTION

This module wraps the C<_propagate> exports of the C library. It is internal:
call the functions of L<Math::RiceMath::Solar> with C<< { value => ..., std_dev => ... } >>
records instead.

=cut
