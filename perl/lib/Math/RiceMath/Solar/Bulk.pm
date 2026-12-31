package Math::RiceMath::Solar::Bulk;
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Scalar::Util          qw(blessed);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Solar::FFI;

my %arity;
my %calls;
my $prefix = 'Math::RiceMath::Solar::FFI::';

sub register {
    my ( $name, $count ) = @_;
    $arity{$name} = $count;
    return;
}

sub native {
    my ( $name, $types ) = @_;
    return $calls{$name}
        //= Math::RiceMath::Solar::FFI::platypus()
        ->function(
        "rm_solar_bulk_$name" => [ @{$types}, "record(${prefix}Detail)*" ] => 'sint32' );
}

sub check {
    my ( $status, $detail ) = @_;
    Math::RiceMath::Solar::Error->from_detail( $status, $detail )->throw if $status;
    return;
}

sub function_id {
    my ($name) = @_;
    croak 'Expected a function name without a null byte' if !defined $name || $name =~ /\0/xms;
    my $out    = 0;
    my $detail = "${prefix}Detail"->new;
    check( native( 'function_id', [ 'string', 'uint32*' ] )->call( $name, \$out, $detail ),
        $detail );
    return $out;
}

sub pointer {
    my ($buffer)  = @_;
    my ($address) = scalar_to_buffer( ${$buffer} );
    return $address;
}

sub stats_record {
    my ($value) = @_;
    croak 'Expected native summary statistics'
        if !blessed($value) || !$value->isa("${prefix}BulkStats");
    return $value;
}

sub call_stats {
    my ( $name, $inputs, $first_row ) = @_;
    my $id = function_id($name);
    croak 'Expected one array for each input'
        if ref $inputs ne 'ARRAY' || !exists $arity{$name} || @{$inputs} != $arity{$name};
    my @lengths;
    for my $column ( @{$inputs} ) {
        croak 'Expected input arrays' if ref $column ne 'ARRAY';
        push @lengths, scalar @{$column};
    }
    my $rows = 0;
    for my $length (@lengths) { $rows = $length if $length > $rows; }
    $rows = 0 if grep { $_ == 0 } @lengths;
    croak 'Input lengths must be the row count or one'
        if grep { $_ != $rows && $_ != 1 } @lengths;
    $first_row //= 0;
    $first_row =~ s/\A0+(?=\d)//xms if !ref $first_row;
    croak 'Expected a nonnegative integer first row'
        if ref $first_row
        || $first_row !~ /\A\d+\z/xms
        || length($first_row) > 20
        || ( length($first_row) == 20 && $first_row gt '18446744073709551615' );

    # Keep each backing scalar alive until the native call has returned.
    my @buffers      = map { pack 'd*', @{$_} } @{$inputs};
    my @pointers     = map { pointer( \$_ ) } @buffers;
    my $input_table  = pack 'J*', @pointers;
    my $length_table = pack 'Q*', @lengths;
    my $values       = pack 'd*', (0) x $rows;
    my $statuses     = pack 'l*', (0) x $rows;
    my $output_table = pack 'J', pointer( \$values );
    my $stats        = "${prefix}BulkStats"->new;
    $stats->size( length ${$stats} );
    $stats->parts(1);
    $stats->first_row($first_row);
    my $detail = "${prefix}Detail"->new;
    my $call   = native( 'call_stats',
        [ qw(uint32 uint64 opaque opaque opaque opaque), "record(${prefix}BulkStats)*" ] );
    check(
        $call->call(
            $id,                       $rows,
            pointer( \$input_table ),  pointer( \$length_table ),
            pointer( \$output_table ), pointer( \$statuses ),
            $stats,                    $detail
        ),
        $detail
    );
    return {
        values => [ unpack 'd*', $values ],
        status => [ unpack 'l*', $statuses ],
        stats  => $stats
    };
}

sub stats_merge {
    my @args = @_;
    my ( $destination, $source ) = map { stats_record($_) } @args;
    croak 'Expected two summaries' if @_ != 2;
    my $detail = "${prefix}Detail"->new;
    my $call   = native( 'stats_merge', [ ("record(${prefix}BulkStats)*") x 2 ] );
    check( $call->call( $destination, $source, $detail ), $detail );
    return $destination;
}

1;

__END__

=head1 NAME

Math::RiceMath::Solar::Bulk - Native summary statistics transport

=cut
