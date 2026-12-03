package Math::RiceMath::Solar;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION   = '0.1.0';
use Math::RiceMath::Solar::FFI;
our @EXPORT_OK;
my @table = map { my ($name, @args) = split / /xms, $_;
    [$name, "rm_solar_$name", \@args] } split /\n/xms, <<'FUNCTIONS';
cos_angle_of_incidence surface_tilt surface_azimuth solar_zenith solar_azimuth
relative_air_mass zenith
absolute_air_mass relative_air_mass pressure
extraterrestrial_irradiance day_of_year solar_constant
haurwitz_ghi zenith
ineichen_perez zenith air_mass linke_turbidity altitude dni_extra
clearness_index ghi zenith dni_extra
erbs_diffuse_fraction clearness_index
erbs ghi zenith dni_extra
sandia_module_temperature poa_global temp_air wind_speed a b
sandia_cell_temperature poa_global temp_air wind_speed a b delta_t
faiman_temperature poa_global temp_air wind_speed u0 u1
pvsyst_temperature poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption
ross_temperature poa_global temp_air noct
noct_simple_temperature poa_global temp_air noct module_efficiency transmittance_absorptance
generic_linear_temperature poa_global temp_air wind_speed u_const du_wind module_efficiency absorptance
boland_diffuse_fraction clearness_index a b
boland ghi zenith dni_extra a b
orgill_hollands_diffuse_fraction clearness_index
orgill_hollands ghi zenith dni_extra
closure_dni ghi dhi zenith
closure_ghi dni dhi zenith
closure_dhi ghi dni zenith
clearsky_index ghi clearsky_ghi max_index
tracker_ideal_rotation solar_zenith solar_azimuth axis_tilt axis_azimuth
profile_angle solar_zenith solar_azimuth surface_azimuth
masking_angle surface_tilt gcr slant_height
row_shaded_fraction profile_angle surface_tilt gcr
masked_sky_view_factor surface_tilt masking_angle
tracker_rotation solar_zenith solar_azimuth axis_tilt axis_azimuth max_angle gcr backtrack
tracker_surface rotation axis_tilt axis_azimuth
FUNCTIONS
for my $row (@table) {
    for my $suffix (q{}, '_f32') {
        my ($name, $c_name, $args) = @{$row};
        my $call;
        push @EXPORT_OK, "$name$suffix";
        no strict 'refs'; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table exports.
        *{"$name$suffix"} = sub {
            $call //= Math::RiceMath::Solar::FFI::bind("$c_name$suffix", $args, length $suffix);
            return $call->(@_);
        };
    }
}


1;

__END__

=head1 NAME

Math::RiceMath::Solar - Solar calculations through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Solar;

=head1 DESCRIPTION

This distribution provides Perl bindings to the RiceMath solar C library
using FFI::Platypus 2.x. Functions take positional arguments. Angles are degrees,
irradiance W/m^2, temperatures degrees Celsius, wind m/s and pressure Pa.
The _f32 functions round inputs and results to single precision. Component
results are hash references (ghi, dni, dhi); tracker_surface returns
surface_tilt and surface_azimuth. All other results are numbers.
RICEMATH_SOLAR_LIB selects the shared library; otherwise the repository
target/release library is used.

=head2 cos_angle_of_incidence / cos_angle_of_incidence_f32

    cos_angle_of_incidence(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth)

=head2 relative_air_mass / relative_air_mass_f32

    relative_air_mass(zenith)

=head2 absolute_air_mass / absolute_air_mass_f32

    absolute_air_mass(relative_air_mass, pressure)

=head2 extraterrestrial_irradiance / extraterrestrial_irradiance_f32

    extraterrestrial_irradiance(day_of_year, solar_constant)

=head2 haurwitz_ghi / haurwitz_ghi_f32

    haurwitz_ghi(zenith)

=head2 ineichen_perez / ineichen_perez_f32

    ineichen_perez(zenith, air_mass, linke_turbidity, altitude, dni_extra)

=head2 clearness_index / clearness_index_f32

    clearness_index(ghi, zenith, dni_extra)

=head2 erbs_diffuse_fraction / erbs_diffuse_fraction_f32

    erbs_diffuse_fraction(clearness_index)

=head2 erbs / erbs_f32

    erbs(ghi, zenith, dni_extra)

=head2 sandia_module_temperature / sandia_module_temperature_f32

    sandia_module_temperature(poa_global, temp_air, wind_speed, a, b)

=head2 sandia_cell_temperature / sandia_cell_temperature_f32

    sandia_cell_temperature(poa_global, temp_air, wind_speed, a, b, delta_t)

=head2 faiman_temperature / faiman_temperature_f32

    faiman_temperature(poa_global, temp_air, wind_speed, u0, u1)

=head2 pvsyst_temperature / pvsyst_temperature_f32

    pvsyst_temperature(poa_global, temp_air, wind_speed, u_c, u_v, module_efficiency, alpha_absorption)

=head2 ross_temperature / ross_temperature_f32

    ross_temperature(poa_global, temp_air, noct)

=head2 noct_simple_temperature / noct_simple_temperature_f32

    noct_simple_temperature(poa_global, temp_air, noct, module_efficiency, transmittance_absorptance)

=head2 generic_linear_temperature / generic_linear_temperature_f32

    generic_linear_temperature(poa_global, temp_air, wind_speed, u_const, du_wind, module_efficiency, absorptance)

=head2 boland_diffuse_fraction / boland_diffuse_fraction_f32

    boland_diffuse_fraction(clearness_index, a, b)

=head2 boland / boland_f32

    boland(ghi, zenith, dni_extra, a, b)

=head2 orgill_hollands_diffuse_fraction / orgill_hollands_diffuse_fraction_f32

    orgill_hollands_diffuse_fraction(clearness_index)

=head2 orgill_hollands / orgill_hollands_f32

    orgill_hollands(ghi, zenith, dni_extra)

=head2 closure_dni / closure_dni_f32

    closure_dni(ghi, dhi, zenith)

=head2 closure_ghi / closure_ghi_f32

    closure_ghi(dni, dhi, zenith)

=head2 closure_dhi / closure_dhi_f32

    closure_dhi(ghi, dni, zenith)

=head2 clearsky_index / clearsky_index_f32

    clearsky_index(ghi, clearsky_ghi, max_index)

=head2 tracker_ideal_rotation / tracker_ideal_rotation_f32

    tracker_ideal_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth)

=head2 profile_angle / profile_angle_f32

    profile_angle(solar_zenith, solar_azimuth, surface_azimuth)

=head2 masking_angle / masking_angle_f32

    masking_angle(surface_tilt, gcr, slant_height)

=head2 row_shaded_fraction / row_shaded_fraction_f32

    row_shaded_fraction(profile_angle, surface_tilt, gcr)

=head2 masked_sky_view_factor / masked_sky_view_factor_f32

    masked_sky_view_factor(surface_tilt, masking_angle)

=head2 tracker_rotation / tracker_rotation_f32

    tracker_rotation(solar_zenith, solar_azimuth, axis_tilt, axis_azimuth, max_angle, gcr, backtrack)

=head2 tracker_surface / tracker_surface_f32

    tracker_surface(rotation, axis_tilt, axis_azimuth)

=head1 ERRORS

Failures throw Math::RiceMath::Solar::Error subclasses: InvalidInput,
NoValue, NullPointer, Panic, UnknownError, or LibraryNotFound. See
L<Math::RiceMath::Solar::Error> for status, kind, kind_name, field, reason,
position and optional numeric detail accessors. Each call owns its detail.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
