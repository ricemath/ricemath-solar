package Math::RiceMath::Solar::FFI;
use 5.020;
use strict;
use warnings;
use FFI::Platypus 2.00;
use FFI::Platypus::Record;
use File::Basename qw(dirname);
use File::Spec;
use Carp qw(croak);
use Math::RiceMath::Solar::Error;
## no critic (Modules::ProhibitMultiplePackages) -- ABI record classes share the internal loader.
package Math::RiceMath::Solar::FFI::Detail {
    FFI::Platypus::Record::record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}

package Math::RiceMath::Solar::FFI::Components {
    FFI::Platypus::Record::record_layout_1( map { ( 'double', $_ ) } qw(ghi dni dhi) );
}

package Math::RiceMath::Solar::FFI::ComponentsF32 {
    FFI::Platypus::Record::record_layout_1( map { ( 'float', $_ ) } qw(ghi dni dhi) );
}

package Math::RiceMath::Solar::FFI::Surface {
    FFI::Platypus::Record::record_layout_1( map { ( 'double', $_ ) }
            qw(surface_tilt surface_azimuth) );
}

package Math::RiceMath::Solar::FFI::SurfaceF32 {
    FFI::Platypus::Record::record_layout_1( map { ( 'float', $_ ) }
            qw(surface_tilt surface_azimuth) );
}
## use critic (Modules::ProhibitMultiplePackages)
my $ffi;

sub library {
    my $root     = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $suffix   = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default  = File::Spec->rel2abs("$root/target/release/libricemath_solar_capi.$suffix");
    my $override = $ENV{RICEMATH_SOLAR_LIB};
    my $path     = $override // $default;
    return $path if -f $path;
    my $message
        = 'Cannot find RiceMath library: RICEMATH_SOLAR_LIB='
        . ( $override // '(unset)' )
        . "; default=$default";
    return Math::RiceMath::Solar::Error::LibraryNotFound->throw( { message => $message } );
}

sub binding {
    my ( $c_name, $names, $single ) = @_;
    if ( !$ffi ) {
        my $path = library();
        $ffi = FFI::Platypus->new( api => 2, lib => $path );
    }
    my $type = $single ? 'float' : 'double';
    my $class
        = $c_name =~ /tracker_surface/xms                                           ? 'Surface'
        : $c_name =~ /(?:ineichen_perez|erbs|boland|orgill_hollands)(?:_f32)?\z/xms ? 'Components'
        :                                                                             q{};
    my $record_class = $class ? __PACKAGE__ . "::$class" . ( $single ? 'F32' : q{} ) : q{};
    my @types        = map { $_ eq 'backtrack' ? 'sint32' : $type } @{$names};
    my $out_type     = $record_class ? "record($record_class)*" : "$type*";
    my $function
        = $ffi->function(
        $c_name => [ @types, $out_type, 'record(Math::RiceMath::Solar::FFI::Detail)*' ] =>
            'sint32' );
    return sub {
        croak "Expected " . scalar( @{$names} ) . " arguments" if @_ != @{$names};
        my $detail = Math::RiceMath::Solar::FFI::Detail->new;
        my $out    = $record_class ? $record_class->new : 0;
        my $status = $function->call( @_, $record_class ? $out : \$out, $detail );
        Math::RiceMath::Solar::Error->from_detail( $status, $detail )->throw if $status;
        return $out                                                          if !$record_class;
        my @fields = $class eq 'Surface' ? qw(surface_tilt surface_azimuth) : qw(ghi dni dhi);
        return { map { $_ => $out->$_() } @fields };
    };
}
1;
__END__

=head1 NAME

Math::RiceMath::Solar::FFI - Internal C library loader and ABI records

=cut
