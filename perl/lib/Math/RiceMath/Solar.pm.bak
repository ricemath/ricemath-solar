package Math::RiceMath::Solar;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION = 'v0.1.2';
use Math::RiceMath::Solar::FFI;
use Math::RiceMath::Solar::Measured;
use Math::RiceMath::Solar::Bulk;
our @EXPORT_OK;
my @table = map { [ split /\s+/xms, $_ ] } split /\n/xms, <<'FUNCTIONS';
cos_angle_of_incidence rm_solar_cos_angle_of_incidence surface_tilt surface_azimuth solar_zenith solar_azimuth
relative_air_mass rm_solar_relative_air_mass zenith
absolute_air_mass rm_solar_absolute_air_mass relative_air_mass pressure
extraterrestrial_irradiance rm_solar_extraterrestrial_irradiance day_of_year solar_constant
haurwitz_ghi rm_solar_haurwitz_ghi zenith
ineichen_perez rm_solar_ineichen_perez zenith air_mass linke_turbidity altitude dni_extra
clearness_index rm_solar_clearness_index ghi zenith dni_extra
erbs_diffuse_fraction rm_solar_erbs_diffuse_fraction clearness_index
erbs rm_solar_erbs ghi zenith dni_extra
sandia_module_temperature rm_solar_sandia_module_temperature poa_global temp_air wind_speed a b
sandia_cell_temperature rm_solar_sandia_cell_temperature poa_global temp_air wind_speed a b delta_t
faiman_temperature rm_solar_faiman_temperature poa_global temp_air wind_speed u0 u1
pvsyst_temperature rm_solar_pvsyst_temperature poa_global temp_air wind_speed u_c u_v module_efficiency alpha_absorption
ross_temperature rm_solar_ross_temperature poa_global temp_air noct
noct_simple_temperature rm_solar_noct_simple_temperature poa_global temp_air noct module_efficiency transmittance_absorptance
generic_linear_temperature rm_solar_generic_linear_temperature poa_global temp_air wind_speed u_const du_wind module_efficiency absorptance
boland_diffuse_fraction rm_solar_boland_diffuse_fraction clearness_index a b
boland rm_solar_boland ghi zenith dni_extra a b
orgill_hollands_diffuse_fraction rm_solar_orgill_hollands_diffuse_fraction clearness_index
orgill_hollands rm_solar_orgill_hollands ghi zenith dni_extra
closure_dni rm_solar_closure_dni ghi dhi zenith
closure_ghi rm_solar_closure_ghi dni dhi zenith
closure_dhi rm_solar_closure_dhi ghi dni zenith
clearsky_index rm_solar_clearsky_index ghi clearsky_ghi max_index
tracker_ideal_rotation rm_solar_tracker_ideal_rotation solar_zenith solar_azimuth axis_tilt axis_azimuth
profile_angle rm_solar_profile_angle solar_zenith solar_azimuth surface_azimuth
masking_angle rm_solar_masking_angle surface_tilt gcr slant_height
row_shaded_fraction rm_solar_row_shaded_fraction profile_angle surface_tilt gcr
masked_sky_view_factor rm_solar_masked_sky_view_factor surface_tilt masking_angle
tracker_rotation rm_solar_tracker_rotation solar_zenith solar_azimuth axis_tilt axis_azimuth max_angle gcr backtrack
tracker_surface rm_solar_tracker_surface rotation axis_tilt axis_azimuth
FUNCTIONS
for my $row (@table) {
    for my $suffix ( q{}, '_f32' ) {
        my ( $name, $c_name, @args ) = @{$row};
        my $call;
        push @EXPORT_OK, "$name$suffix";
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table exports.
        my $plain = sub {
            $call
                //= Math::RiceMath::Solar::FFI::binding( "$c_name$suffix", \@args, length $suffix );
            return $call->(@_);
        };
        *{"$name$suffix"}
            = length $suffix
            ? $plain
            : Math::RiceMath::Solar::Measured::wrap( $name, $c_name, \@args, $plain );
    }
}

# Part 3 names stay out of @EXPORT_OK; call them by full name or through can().
our @EXPORT_PART3;
my @part3 = map { [ split /\s+/xms, $_ ] } split /\n/xms, <<'PART3';
schlick_iam rm_solar_schlick_iam aoi
ashrae_iam rm_solar_ashrae_iam aoi b0
martin_ruiz_iam rm_solar_martin_ruiz_iam aoi a_r
physical_iam rm_solar_physical_iam aoi n extinction thickness
hour_angle rm_solar_hour_angle hours_ut longitude equation_of_time
sunset_hour_angle rm_solar_sunset_hour_angle latitude declination
daily_extraterrestrial_horizontal rm_solar_daily_extraterrestrial_horizontal latitude declination dni_extra
isotropic_sky_diffuse rm_solar_isotropic_sky_diffuse surface_tilt dhi
ground_diffuse rm_solar_ground_diffuse surface_tilt ghi albedo
beam_component rm_solar_beam_component surface_tilt surface_azimuth solar_zenith solar_azimuth dni
hay_davies_sky_diffuse rm_solar_hay_davies_sky_diffuse surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra
reindl_sky_diffuse rm_solar_reindl_sky_diffuse surface_tilt surface_azimuth solar_zenith solar_azimuth dni ghi dhi dni_extra
klucher_sky_diffuse rm_solar_klucher_sky_diffuse surface_tilt surface_azimuth solar_zenith solar_azimuth ghi dhi
king_sky_diffuse rm_solar_king_sky_diffuse surface_tilt solar_zenith ghi dhi
airmass_kasten1966 rm_solar_airmass_kasten1966 zenith
disc_kn rm_solar_disc_kn kt airmass
disc rm_solar_disc ghi zenith i0_normal airmass_absolute
perez_sky_diffuse rm_solar_perez_sky_diffuse surface_tilt surface_azimuth solar_zenith solar_azimuth dni dhi dni_extra airmass_absolute
PART3
Math::RiceMath::Solar::Bulk::register( $_->[0], scalar( @{$_} ) - 2 ) for @table, @part3;
my %twin = map { $_ => 1 } qw(analytic_sun_position sapm_iam table_iam
    desoto_parameters current_at_voltage voltage_at_current open_circuit_voltage
    short_circuit_current max_power_point perez_components);

sub install_part3 {
    my ( $name, $maker, $measured ) = @_;
    push @EXPORT_PART3, $name;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table functions.
    my $plain = sub { return ( $maker->() )->(@_) };
    *{$name} = $measured ? Math::RiceMath::Solar::Measured::wrap( @{$measured}, $plain ) : $plain;
    return;
}

for my $row (@part3) {
    my ( $name, $c_name, @args ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $call;
        install_part3(
            "$name$suffix",
            sub {
                return $call //= Math::RiceMath::Solar::FFI::binding( "$c_name$suffix", \@args,
                    length $suffix );
            },
            length $suffix ? undef : [ $name, $c_name, \@args ]
        );
    }
}
for my $name ( Math::RiceMath::Solar::FFI::special_names() ) {
    my $inputs = Math::RiceMath::Solar::Measured::special_inputs($name);
    for my $suffix ( q{}, ( $twin{$name} ? '_f32' : () ) ) {
        my $call;
        install_part3(
            "$name$suffix",
            sub {
                return $call
                    //= Math::RiceMath::Solar::FFI::binding_special( $name, length $suffix );
            },
            ( length $suffix || !$inputs ) ? undef : [ $name, "rm_solar_$name", $inputs ]
        );
    }
}

sub function_id { my @args = @_; return Math::RiceMath::Solar::Bulk::function_id(@args) }
sub call_stats  { my @args = @_; return Math::RiceMath::Solar::Bulk::call_stats(@args) }
sub stats_merge { my @args = @_; return Math::RiceMath::Solar::Bulk::stats_merge(@args) }

my ( $delta_t, $delta_t_f32 );

my $delta_t_plain = sub {
    my @args = @_;
    return ( $delta_t //= Math::RiceMath::Solar::FFI::binding( 'rm_solar_delta_t', ['year'], 0 ) )
        ->(@args);
};
{
    no warnings 'once';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- Install by glob.
    *delta_t = Math::RiceMath::Solar::Measured::wrap( 'delta_t', 'rm_solar_delta_t', ['year'],
        $delta_t_plain );
}

sub delta_t_f32 {
    my @args = @_;
    return ( $delta_t_f32
            //= Math::RiceMath::Solar::FFI::binding( 'rm_solar_delta_t_f32', ['year'], 1 ) )
        ->(@args);
}

1;

__END__

=encoding utf8

=head1 NAME

Math::RiceMath::Solar - Solar position, sunlight, panel and panel-temperature calculations from the verified RiceMath Rust core

=head1 VERSION

This document describes version v0.1.1 of Math::RiceMath::Solar.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(haurwitz_ghi erbs faiman_temperature);

    # Clear-sky global horizontal irradiance, Sun zenith 30 degrees.
    printf "Clear-sky GHI: %.6f W/m^2\n", haurwitz_ghi(30);

    # Split 800 W/m^2 of GHI into direct and diffuse parts.
    my $parts = erbs( 800, 30, 1367 );
    printf "Erbs GHI/DNI/DHI: %.6f %.6f %.6f W/m^2\n", @{$parts}{qw(ghi dni dhi)};

    # Panel temperature from the Faiman model.
    printf "Faiman temperature: %.6f C\n", faiman_temperature( 800, 20, 2, 25, 6.84 );

=head1 DESCRIPTION

This library helps you estimate sunlight on a solar panel.
It tells you where the Sun will be for a place and time.
It estimates how much sunlight reaches the panel.
It also estimates how hot the panel will get.
Engineers and programmers can use these results to plan a solar energy system.

Math::RiceMath::Solar gives these calculations to Perl.
The verified Rust core does the work.
The Perl module calls the core through the C<ricemath-solar-capi> C shared library.
The call uses L<FFI::Platypus>.
Get a prebuilt library from L<https://github.com/ricemath/ricemath-solar/releases>.
You can also set C<RICEMATH_SOLAR_LIB> to the full path of the library file.

Every function takes positional arguments.
Angles are in degrees.
Irradiance is in W/m^2.
Temperatures are in degrees Celsius.
Wind speed is in m/s.
Pressure is in Pa.
Heights are in metres.
A function that returns several values returns a hash reference.

Most functions also have a single-precision call with the suffix C<_f32>.
It rounds the inputs to single precision (32-bit numbers).
It gives a result that Perl shows as an ordinary number.
Time and solar position functions work in double precision only.

A missing explicit library path raises C<LibraryNotFound>.
Without an override, the loader checks C<Alien::RiceMath>, installed share directories, C<FFI::CheckLib>, system library paths, and the repository C<target/release> directory, in that order.
The helper modules are optional.
Linux uses C<.so> files.
macOS uses C<.dylib> files.
Windows uses C<.dll> files.

=head1 INSTALLATION

First, get the C<ricemath-solar-capi> shared library.
Download a prebuilt archive from L<https://github.com/ricemath/ricemath-solar/releases>.
Then set C<RICEMATH_SOLAR_LIB> to the full path of the library file.
You can also install the library in a system library path.

Then install the module from CPAN:

    cpanm Math::RiceMath::Solar

The module needs Perl 5.20 or later, and L<FFI::Platypus> 2.00 or later.
The tests also need Test2::V0.

=head1 EXPORTS

The module exports nothing by default.
Name the functions that you want in the C<use> line.
All names in C<@Math::RiceMath::Solar::EXPORT_OK> can be imported.
Each of them has a C<_f32> twin in the same list.

    use Math::RiceMath::Solar qw(erbs erbs_f32);

Some functions are not exportable.
They are listed in C<@Math::RiceMath::Solar::EXPORT_PART3>.
Call them by their full name, for example:

    my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );

=head1 FUNCTIONS

Each section below shows the call, the inputs with their limits, the result, the errors and an example.
A C<_f32> section gives only a pointer to the double-precision function.
Functions that are not in C<@Math::RiceMath::Solar::EXPORT_OK> have no C<_f32> section here.
Their single-precision twin, where it exists, takes the same arguments and has the same name plus C<_f32>.

=head2 julian_day

B<In plain words.> Turns a calendar date into a continuous day count. Use it to supply a time to a Sun position calculation.

B<Call.> 

      my $result = Math::RiceMath::Solar::julian_day( $year, $month, $day );

C<julian_day> has no single-precision call: it works in double precision only.

B<Inputs.> Perl numbers, in this order.

C<year>. Type: Integer Unit: year number Meaning: calendar year Limits: integer [-2000, 6000].

C<month>. Type: Integer Unit: month number Meaning: January is 1 Limits: integer [1, 12].

C<day>. Type: Number Unit: days Meaning: day of month with a fraction for time Limits: [1, 32).

B<Result.> Julian day in days. Year 0 means 1 BCE. Days after the end of a month roll into the next month.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::julian_day(2024, 6, 21.5);
    printf "%.6f\n", $result;

Output:

    2460483.000000

B<Method.> Uses the Julian calendar before 1582-10-15 and the Gregorian calendar from that date.


=head2 unix_to_julian_day

B<In plain words.> Turns a computer time stamp into a continuous day count. Use it when your time is in seconds since 1970.

B<Call.> 

      my $result = Math::RiceMath::Solar::unix_to_julian_day( $seconds );

C<unix_to_julian_day> has no single-precision call: it works in double precision only.

B<Inputs.> Perl numbers, in this order.

C<seconds>. Type: Number Unit: seconds since 1970-01-01 00:00 UTC Meaning: any finite value Limits: leap seconds are not counted.

B<Result.> Julian day in days.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::unix_to_julian_day(1718971200);
    printf "%.6f\n", $result;

Output:

    2460483.000000

B<Method.> Converts Unix seconds to days and adds the epoch offset.


=head2 spa_geocentric

B<In plain words.> Finds the Sun position as seen from the centre of Earth. Calculate it once when several sites need the position at the same time.

B<Call.> 

      my $result = Math::RiceMath::Solar::spa_geocentric( $jd, $delta_t );

C<spa_geocentric> has no single-precision call: it works in double precision only.

B<Inputs.> Perl numbers, in this order.

C<jd>. Type: Number Unit: UT days Meaning: Julian day Limits: [990557.5, 3912880.5].

C<delta_t>. Type: Number Unit: seconds Meaning: TT minus UT Limits: [-8000, 8000].

B<Result.> C<Geocentric>: heliocentric_longitude, heliocentric_latitude, nutation_longitude, nutation_obliquity, true_obliquity, apparent_longitude, apparent_sidereal_time, right_ascension and declination in degrees; radius_vector in AU; equation_of_time in minutes.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );
    my $result = Math::RiceMath::Solar::spa_geocentric($jd, 69);
    printf "heliocentric_longitude: %.6f\n", $result->{heliocentric_longitude};
    printf "heliocentric_latitude: %.6f\n", $result->{heliocentric_latitude};
    printf "radius_vector: %.6f\n", $result->{radius_vector};
    printf "nutation_longitude: %.6f\n", $result->{nutation_longitude};
    printf "nutation_obliquity: %.6f\n", $result->{nutation_obliquity};
    printf "true_obliquity: %.6f\n", $result->{true_obliquity};
    printf "apparent_longitude: %.6f\n", $result->{apparent_longitude};
    printf "apparent_sidereal_time: %.6f\n", $result->{apparent_sidereal_time};
    printf "right_ascension: %.6f\n", $result->{right_ascension};
    printf "declination: %.6f\n", $result->{declination};
    printf "equation_of_time: %.6f\n", $result->{equation_of_time};

Output:

    heliocentric_longitude: 270.608788
    heliocentric_latitude: 0.000182
    radius_vector: 1.016235
    nutation_longitude: -0.000968
    nutation_obliquity: 0.002291
    true_obliquity: 23.438400
    apparent_longitude: 90.602219
    apparent_sidereal_time: 90.175913
    right_ascension: 90.656373
    declination: 23.436846
    equation_of_time: -1.918449

B<Method.> Uses the geocentric part of the Reda and Andreas solar position algorithm.


=head2 spa_topocentric

B<In plain words.> Finds where the Sun appears in the sky at your site. Use it after you calculate the position from the centre of Earth.

B<Call.> 

      my $result = Math::RiceMath::Solar::spa_topocentric( $geocentric, $site );

C<spa_topocentric> has no single-precision call: it works in double precision only.

B<Inputs.> Perl numbers, in this order.

C<geocentric>. Type: Hash reference Unit: C<Geocentric> Meaning: right_ascension and apparent_sidereal_time: any finite degrees Limits: declination: [-90, 90] degrees; radius_vector: greater than 0 AU; other fields are unused.

C<site>. Type: Hash reference Unit: C<Site>, the observer location and air conditions:

C<site.latitude>. Type: Number Unit: degrees north Meaning: site latitude Limits: [-90, 90].

C<site.longitude>. Type: Number Unit: degrees east Meaning: site longitude Limits: [-180, 180].

C<site.elevation>. Type: Number Unit: m above sea level Meaning: site height Limits: at least -6500000.

C<site.pressure>. Type: Number Unit: millibar (hPa) Meaning: local air pressure Limits: (0, 5000].

C<site.temperature>. Type: Number Unit:  degreesC Meaning: local air temperature Limits: [-273, 6000].

C<site.atmospheric_refraction>. Type: Number Unit: degrees Meaning: air bending at sunrise and sunset Limits: [-5, 5].

B<Result.> C<Topocentric>: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees; azimuth runs eastward from north.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $site = { latitude => 40, longitude => -105, elevation => 1600, pressure => 835, temperature => 15, atmospheric_refraction => 0.5667 };
    my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );
    my $geo = Math::RiceMath::Solar::spa_geocentric( $jd, 69 );
    my $result = Math::RiceMath::Solar::spa_topocentric($geo, $site);
    printf "hour_angle: %.6f\n", $result->{hour_angle};
    printf "right_ascension: %.6f\n", $result->{right_ascension};
    printf "declination: %.6f\n", $result->{declination};
    printf "elevation_uncorrected: %.6f\n", $result->{elevation_uncorrected};
    printf "elevation: %.6f\n", $result->{elevation};
    printf "zenith: %.6f\n", $result->{zenith};
    printf "azimuth: %.6f\n", $result->{azimuth};

Output:

    hour_angle: 254.517604
    right_ascension: 90.658310
    declination: 23.435240
    elevation_uncorrected: 3.900453
    elevation: 4.056936
    zenith: 85.943064
    azimuth: 62.408077

B<Method.> Applies SPA parallax and air refraction corrections.


=head2 solar_position

B<In plain words.> Finds where the Sun appears in the sky at a place and time. Use it to choose the direction of a panel.

B<Call.> 

      my $result = Math::RiceMath::Solar::solar_position( $jd, $delta_t, $site );

C<solar_position> has no single-precision call: it works in double precision only.

B<Inputs.> Perl numbers, in this order.

C<jd>. Type: Number Unit: UT days Meaning: Julian day Limits: [990557.5, 3912880.5].

C<delta_t>. Type: Number Unit: seconds Meaning: TT minus UT Limits: [-8000, 8000].

C<site>. Type: Hash reference Unit: C<Site>, the observer location and air conditions:

C<site.latitude>. Type: Number Unit: degrees north Meaning: site latitude Limits: [-90, 90].

C<site.longitude>. Type: Number Unit: degrees east Meaning: site longitude Limits: [-180, 180].

C<site.elevation>. Type: Number Unit: m above sea level Meaning: site height Limits: at least -6500000.

C<site.pressure>. Type: Number Unit: millibar (hPa) Meaning: local air pressure Limits: (0, 5000].

C<site.temperature>. Type: Number Unit:  degreesC Meaning: local air temperature Limits: [-273, 6000].

C<site.atmospheric_refraction>. Type: Number Unit: degrees Meaning: air bending at sunrise and sunset Limits: [-5, 5].

B<Result.> C<Topocentric>: hour_angle, right_ascension, declination, elevation_uncorrected, elevation, zenith and azimuth in degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $site = { latitude => 40, longitude => -105, elevation => 1600, pressure => 835, temperature => 15, atmospheric_refraction => 0.5667 };
    my $jd = Math::RiceMath::Solar::julian_day( 2024, 6, 21.5 );
    my $result = Math::RiceMath::Solar::solar_position($jd, 69, $site);
    printf "hour_angle: %.6f\n", $result->{hour_angle};
    printf "right_ascension: %.6f\n", $result->{right_ascension};
    printf "declination: %.6f\n", $result->{declination};
    printf "elevation_uncorrected: %.6f\n", $result->{elevation_uncorrected};
    printf "elevation: %.6f\n", $result->{elevation};
    printf "zenith: %.6f\n", $result->{zenith};
    printf "azimuth: %.6f\n", $result->{azimuth};

Output:

    hour_angle: 254.517604
    right_ascension: 90.658310
    declination: 23.435240
    elevation_uncorrected: 3.900453
    elevation: 4.056936
    zenith: 85.943064
    azimuth: 62.408077

B<Method.> Runs both parts of the Reda and Andreas solar position algorithm.


=head2 sun_rise_transit_set

B<In plain words.> Estimates sunrise, local solar noon and sunset for one day. Use it to find the hours with daylight.

B<Call.> 

      my $result = Math::RiceMath::Solar::sun_rise_transit_set( $jd_0h_ut, $delta_t, $site );

C<sun_rise_transit_set> has no single-precision call: it works in double precision only.

B<Inputs.> Perl numbers, in this order.

C<jd_0h_ut>. Type: Number Unit: UT days Meaning: Julian day at midnight, ending in .5 Limits: [990557.5, 3912880.5], with both neighbouring days in that range.

C<delta_t>. Type: Number Unit: seconds Meaning: TT minus UT Limits: [-8000, 8000].

C<site>. Type: Hash reference Unit: C<Site>, the observer location and air conditions:

C<site.latitude>. Type: Number Unit: degrees north Meaning: site latitude Limits: [-90, 90].

C<site.longitude>. Type: Number Unit: degrees east Meaning: site longitude Limits: [-180, 180].

C<site.elevation>. Type: Number Unit: m above sea level Meaning: site height Limits: at least -6500000.

C<site.pressure>. Type: Number Unit: millibar (hPa) Meaning: local air pressure Limits: (0, 5000].

C<site.temperature>. Type: Number Unit:  degreesC Meaning: local air temperature Limits: [-273, 6000].

C<site.atmospheric_refraction>. Type: Number Unit: degrees Meaning: air bending at sunrise and sunset Limits: [-5, 5].

B<Result.> C<SunTimes>: sunrise, transit and sunset as UT day fractions relative to the supplied midnight; corrections may move events outside [0, 1), and events can cross midnight.

B<Errors.> An input breaks its stated rule, a neighbouring day is outside the SPA range, no sunrise or sunset crossing exists (including polar day, polar night or tangency), or a result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $site = { latitude => 40, longitude => -105, elevation => 1600, pressure => 835, temperature => 15, atmospheric_refraction => 0.5667 };
    my $jd0 = Math::RiceMath::Solar::julian_day( 2024, 6, 21 );
    my $result = Math::RiceMath::Solar::sun_rise_transit_set($jd0, 69, $site);
    printf "transit: %.6f\n", $result->{transit};
    printf "sunrise: %.6f\n", $result->{sunrise};
    printf "sunset: %.6f\n", $result->{sunset};

Output:

    transit: 0.793045
    sunrise: 0.480195
    sunset: 0.105749

B<Method.> Interpolates three SPA days and applies one event correction at a fixed -0.8333 degree horizon.


=head2 hour_angle

B<In plain words.> Tells you how far the Sun is from local solar noon. Use it before a simple Sun direction calculation.

B<Call.> 

      my $result = Math::RiceMath::Solar::hour_angle( $hours_ut, $longitude, $equation_of_time );

C<hour_angle_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<hours_ut>. Type: Number Unit: UT hours since midnight Meaning: [0, 24].

C<longitude>. Type: Number Unit: degrees east Meaning: site longitude Limits: [-180, 180].

C<equation_of_time>. Type: Number Unit: minutes Meaning: apparent minus mean solar time Limits: [-30, 30].

B<Result.> Hour angle in degrees, [-180, 180).

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::hour_angle(18, -105, 1.7);
    printf "%.6f\n", $result;

Output:

    -14.575000

B<Method.> Adjusts UT for longitude and the equation of time.

Single-precision example:

    my $result = Math::RiceMath::Solar::hour_angle_f32(18, -105, 1.7);

=head2 analytic_sun_position

B<In plain words.> Finds a simple Sun direction from its seasonal position and time of day. Use it when you do not need air bending or observer-distance corrections.

B<Call.> 

      my $result = Math::RiceMath::Solar::analytic_sun_position( $latitude, $declination, $hour_angle );

C<analytic_sun_position_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<latitude>. Type: Number Unit: degrees north Meaning: site latitude Limits: [-90, 90].

C<declination>. Type: Number Unit: degrees Meaning: Sun angle north of the equator Limits: [-24, 24].

C<hour_angle>. Type: Number Unit: degrees Meaning: Sun angle relative to local noon Limits: [-180, 180].

B<Result.> Pair (zenith, azimuth) in degrees; azimuth [0, 360), using the SPA direction convention at straight up or straight down.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::analytic_sun_position(40, 23.4, 15);
    printf "zenith: %.6f\n", $result->{zenith};
    printf "azimuth: %.6f\n", $result->{azimuth};

Output:

    zenith: 20.873875
    azimuth: 221.808383

B<Method.> Rotates equatorial coordinates into the local sky.

Single-precision example:

    my $result = Math::RiceMath::Solar::analytic_sun_position_f32(40, 23.4, 15);

=head2 sunset_hour_angle

B<In plain words.> Finds how far after solar noon sunset occurs. Use it to estimate day length without air bending.

B<Call.> 

      my $result = Math::RiceMath::Solar::sunset_hour_angle( $latitude, $declination );

C<sunset_hour_angle_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<latitude>. Type: Number Unit: degrees north Meaning: site latitude Limits: [-90, 90].

C<declination>. Type: Number Unit: degrees Meaning: Sun angle north of the equator Limits: [-24, 24].

B<Result.> Sunset hour angle in degrees; 180 for polar day and 0 for polar night.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::sunset_hour_angle(40, 23.4);
    printf "%.6f\n", $result;

Output:

    111.291366

B<Method.> Uses the geometric horizon with polar limits.

Single-precision example:

    my $result = Math::RiceMath::Solar::sunset_hour_angle_f32(40, 23.4);

=head2 daily_extraterrestrial_horizontal

B<In plain words.> Estimates the sunlight energy for a whole day before air weakens it. Use it as a reference for daily sunlight on level ground.

B<Call.> 

      my $result = Math::RiceMath::Solar::daily_extraterrestrial_horizontal( $latitude, $declination, $dni_extra );

C<daily_extraterrestrial_horizontal_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<latitude>. Type: Number Unit: degrees north Meaning: site latitude Limits: [-90, 90].

C<declination>. Type: Number Unit: degrees Meaning: Sun angle north of the equator Limits: [-24, 24].

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: sunlight outside the atmosphere, held constant for the day Limits: at least 0.

B<Result.> Daily horizontal irradiation in Wh/m^2.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::daily_extraterrestrial_horizontal(40, 23.4, 1367);
    printf "%.6f\n", $result;

Output:

    12019.131812

B<Method.> Integrates geometric sunlight from sunrise to sunset.

Single-precision example:

    my $result = Math::RiceMath::Solar::daily_extraterrestrial_horizontal_f32(40, 23.4, 1367);

=head2 cos_angle_of_incidence

B<In plain words.> Tells you how directly sunlight strikes a surface. Use it to compare panel directions.

B<Call.> 

      my $result = cos_angle_of_incidence( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth );

C<cos_angle_of_incidence_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

B<Result.> Dimensionless cosine in [-1, 1]; negative means the Sun is behind the surface.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(cos_angle_of_incidence);

    my $result = cos_angle_of_incidence(20, 180, 30, 170);
    printf "%.6f\n", $result;

Output:

    0.982210

B<Method.> Takes the dot product of the Sun direction and the surface normal.


=head2 cos_angle_of_incidence_f32

Single-precision twin of C<cos_angle_of_incidence>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<cos_angle_of_incidence> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::cos_angle_of_incidence_f32(20, 180, 30, 170);

=head2 relative_air_mass

B<In plain words.> Estimates how much air sunlight passes through. Use it to estimate how strongly the air weakens sunlight.

B<Call.> 

      my $result = relative_air_mass( $zenith );

C<relative_air_mass_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

B<Result.> Relative air mass, dimensionless.

B<Errors.> Zenith is not finite or outside [0, 180], or the Sun is below the horizon (zenith greater than 90 degrees). Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(relative_air_mass);

    my $result = relative_air_mass(30);
    printf "%.6f\n", $result;

Output:

    1.153992

B<Method.> Uses the Kasten and Young model.


=head2 relative_air_mass_f32

Single-precision twin of C<relative_air_mass>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<relative_air_mass> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::relative_air_mass_f32(30);

=head2 absolute_air_mass

B<In plain words.> Adjusts the sunlight path through air for local pressure. Use it at a site above or below sea level.

B<Call.> 

      my $result = absolute_air_mass( $relative_air_mass, $pressure );

C<absolute_air_mass_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<relative_air_mass>. Type: Number Unit: dimensionless Meaning: uncorrected air mass Limits: greater than 0.

C<pressure>. Type: Number Unit: Pa Meaning: local air pressure Limits: greater than 0.

B<Result.> Pressure-corrected air mass, dimensionless.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(absolute_air_mass);

    my $result = absolute_air_mass(1.15, 101325);
    printf "%.6f\n", $result;

Output:

    1.150000

B<Method.> Scales relative air mass by pressure relative to 101325 Pa.


=head2 absolute_air_mass_f32

Single-precision twin of C<absolute_air_mass>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<absolute_air_mass> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::absolute_air_mass_f32(1.15, 101325);

=head2 extraterrestrial_irradiance

B<In plain words.> Estimates sunlight power outside the air around Earth for a day of the year. Use it as the starting light level for a sunlight model.

B<Call.> 

      my $result = extraterrestrial_irradiance( $day_of_year, $solar_constant );

C<extraterrestrial_irradiance_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<day_of_year>. Type: Number Unit: days Meaning: January 1 at midnight is 1 Limits: [1, 367).

C<solar_constant>. Type: Number Unit: W/m^2 Meaning: reference sunlight power Limits: greater than 0.

B<Result.> Direct normal irradiance in W/m^2.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(extraterrestrial_irradiance);

    my $result = extraterrestrial_irradiance(172, 1367);
    printf "%.6f\n", $result;

Output:

    1322.494291

B<Method.> Uses the Spencer seasonal series.


=head2 extraterrestrial_irradiance_f32

Single-precision twin of C<extraterrestrial_irradiance>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<extraterrestrial_irradiance> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::extraterrestrial_irradiance_f32(172, 1367);

=head2 tracker_ideal_rotation

B<In plain words.> Finds the turn that points a panel toward the Sun around one axis. Use it before you apply movement limits or row shade control.

B<Call.> 

      my $result = tracker_ideal_rotation( $solar_zenith, $solar_azimuth, $axis_tilt, $axis_azimuth );

C<tracker_ideal_rotation_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<axis_tilt>. Type: Number Unit: degrees Meaning: axis slope above horizontal Limits: [0, 90).

C<axis_azimuth>. Type: Number Unit: degrees eastward from north Meaning: direction in which axis rises Limits: [-360, 360].

B<Result.> Rotation in degrees; positive is clockwise when looking along the axis azimuth.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(tracker_ideal_rotation);

    my $result = tracker_ideal_rotation(40, 100, 0, 180);
    printf "%.6f\n", $result;

Output:

    -39.568687

B<Method.> Projects the Sun direction into the tracker frame.


=head2 tracker_ideal_rotation_f32

Single-precision twin of C<tracker_ideal_rotation>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<tracker_ideal_rotation> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::tracker_ideal_rotation_f32(40, 100, 0, 180);

=head2 tracker_rotation

B<In plain words.> Finds a panel turn within its movement limits. You can also reduce shade between rows.

B<Call.> 

      my $result = tracker_rotation( $solar_zenith, $solar_azimuth, $axis_tilt, $axis_azimuth, $max_angle, $gcr, $backtrack );

C<tracker_rotation_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<axis_tilt>. Type: Number Unit: degrees Meaning: axis slope above horizontal Limits: [0, 90).

C<axis_azimuth>. Type: Number Unit: degrees eastward from north Meaning: direction in which axis rises Limits: [-360, 360].

C<max_angle>. Type: Number Unit: degrees Meaning: maximum movement each way Limits: (0, 90].

C<gcr>. Type: Number Unit: dimensionless Meaning: row width divided by row spacing Limits: (0, 1].

C<backtrack>. Type: Number (0 or 1) Unit: boolean, no unit Meaning: true enables row shade control, false disables it.

B<Result.> Rotation in degrees, within +/-max_angle.

B<Errors.> An input breaks its stated rule, solar_zenith is at least 90 degrees, or a result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(tracker_rotation);

    my $result = tracker_rotation(40, 100, 0, 180, 60, 0.4, 1);
    printf "%.6f\n", $result;

Output:

    -39.568687

B<Method.> Applies optional backtracking to the ideal turn, then limits the movement.


=head2 tracker_rotation_f32

Single-precision twin of C<tracker_rotation>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<tracker_rotation> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::tracker_rotation_f32(40, 100, 0, 180, 60, 0.4, 1);

=head2 tracker_surface

B<In plain words.> Tells you the slope and direction of a panel after a tracker turns it. Use these angles to calculate light on the panel.

B<Call.> 

      my $result = tracker_surface( $rotation, $axis_tilt, $axis_azimuth );

C<tracker_surface_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<rotation>. Type: Number Unit: degrees Meaning: tracker turn Limits: [-180, 180].

C<axis_tilt>. Type: Number Unit: degrees Meaning: axis slope above horizontal Limits: [0, 90).

C<axis_azimuth>. Type: Number Unit: degrees eastward from north Meaning: direction in which axis rises Limits: [-360, 360].

B<Result.> Pair (tilt, azimuth) in degrees; azimuth [0, 360).

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(tracker_surface);

    my $result = tracker_surface(25, 0, 180);
    printf "surface_tilt: %.6f\n", $result->{surface_tilt};
    printf "surface_azimuth: %.6f\n", $result->{surface_azimuth};

Output:

    surface_tilt: 25.000000
    surface_azimuth: 270.000000

B<Method.> Rotates the panel normal around the tracker axis.


=head2 tracker_surface_f32

Single-precision twin of C<tracker_surface>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<tracker_surface> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::tracker_surface_f32(25, 0, 180);

=head2 profile_angle

B<In plain words.> Finds the Sun height in a vertical slice across a panel row. Use it to calculate shade from the row in front.

B<Call.> 

      my $result = profile_angle( $solar_zenith, $solar_azimuth, $surface_azimuth );

C<profile_angle_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

B<Result.> Profile angle in degrees.

B<Errors.> An input breaks its stated rule, zenith is greater than 90 degrees, or a result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(profile_angle);

    my $result = profile_angle(40, 100, 180);
    printf "%.6f\n", $result;

Output:

    81.709880

B<Method.> Projects the Sun direction onto the vertical plane across the row.


=head2 profile_angle_f32

Single-precision twin of C<profile_angle>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<profile_angle> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::profile_angle_f32(40, 100, 180);

=head2 masking_angle

B<In plain words.> Finds how high the next row blocks the sky from a point on a panel. Use it to estimate lost sky light.

B<Call.> 

      my $result = masking_angle( $surface_tilt, $gcr, $slant_height );

C<masking_angle_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: row slope Limits: [0, 90].

C<gcr>. Type: Number Unit: dimensionless Meaning: row width divided by row spacing Limits: (0, 1].

C<slant_height>. Type: Number Unit: dimensionless Meaning: point height along the panel, 0 at bottom and 1 at top Limits: [0, 1].

B<Result.> Masking angle in degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(masking_angle);

    my $result = masking_angle(20, 0.4, 0.5);
    printf "%.6f\n", $result;

Output:

    4.814945

B<Method.> Uses the line from the panel point to the neighbouring row edge.


=head2 masking_angle_f32

Single-precision twin of C<masking_angle>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<masking_angle> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::masking_angle_f32(20, 0.4, 0.5);

=head2 row_shaded_fraction

B<In plain words.> Estimates what part of a panel row is shaded by the row in front. Use it for long rows on flat ground.

B<Call.> 

      my $result = row_shaded_fraction( $profile_angle, $surface_tilt, $gcr );

C<row_shaded_fraction_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<profile_angle>. Type: Number Unit: degrees Meaning: Sun height in the row slice Limits: [0, 180].

C<surface_tilt>. Type: Number Unit: degrees Meaning: row slope Limits: [0, 90].

C<gcr>. Type: Number Unit: dimensionless Meaning: row width divided by row spacing Limits: (0, 1].

B<Result.> Shaded fraction, dimensionless, [0, 1].

B<Errors.> An input breaks its stated rule, profile_angle plus surface_tilt is zero or at least 180 degrees, or no front-side light exists. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(row_shaded_fraction);

    my $result = row_shaded_fraction(30, 20, 0.4);
    printf "%.6f\n", $result;

Output:

    0.000000

B<Method.> Intersects the Sun ray with the next row in a vertical slice.


=head2 row_shaded_fraction_f32

Single-precision twin of C<row_shaded_fraction>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<row_shaded_fraction> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::row_shaded_fraction_f32(30, 20, 0.4);

=head2 masked_sky_view_factor

B<In plain words.> Estimates how much sky light remains after another row blocks part of the view. Use it to reduce sky light on a fixed row.

B<Call.> 

      my $result = masked_sky_view_factor( $surface_tilt, $masking_angle );

C<masked_sky_view_factor_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: row slope Limits: [0, 90].

C<masking_angle>. Type: Number Unit: degrees Meaning: obstruction height Limits: [0, 90].

B<Result.> Sky view factor, dimensionless.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(masked_sky_view_factor);

    my $result = masked_sky_view_factor(20, 10);
    printf "%.6f\n", $result;

Output:

    0.933013

B<Method.> Uses the cosine half-angle form for the visible sky.


=head2 masked_sky_view_factor_f32

Single-precision twin of C<masked_sky_view_factor>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<masked_sky_view_factor> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::masked_sky_view_factor_f32(20, 10);

=head2 haurwitz_ghi

B<In plain words.> Estimates sunlight on level ground when the sky is clear. Use it when only the Sun height is available.

B<Call.> 

      my $result = haurwitz_ghi( $zenith );

C<haurwitz_ghi_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

B<Result.> GHI in W/m^2; zero at zenith at least 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(haurwitz_ghi);

    my $result = haurwitz_ghi(30);
    printf "%.6f\n", $result;

Output:

    888.271335

B<Method.> Uses the Haurwitz clear-sky model.


=head2 haurwitz_ghi_f32

Single-precision twin of C<haurwitz_ghi>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<haurwitz_ghi> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::haurwitz_ghi_f32(30);

=head2 ineichen_perez

B<In plain words.> Estimates direct and scattered sunlight under a clear sky. Use it when you know the site height and air clarity.

B<Call.> 

      my $result = ineichen_perez( $zenith, $air_mass, $linke_turbidity, $altitude, $dni_extra );

C<ineichen_perez_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<air_mass>. Type: Number Unit: dimensionless Meaning: pressure-corrected air mass Limits: greater than 0.

C<linke_turbidity>. Type: Number Unit: dimensionless Meaning: air weakening factor Limits: at least 1.

C<altitude>. Type: Number Unit: m above sea level Meaning: site height Limits: [-1000, 10000].

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

B<Result.> C<Components> with ghi, dni and dhi in W/m^2; all zero at zenith at least 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(ineichen_perez);

    my $result = ineichen_perez(30, 1.15, 3, 100, 1367);
    printf "ghi: %.6f\n", $result->{ghi};
    printf "dni: %.6f\n", $result->{dni};
    printf "dhi: %.6f\n", $result->{dhi};

Output:

    ghi: 899.575163
    dni: 921.404717
    dhi: 101.615271

B<Method.> Uses Ineichen and Perez without the Perez enhancement factor.


=head2 ineichen_perez_f32

Single-precision twin of C<ineichen_perez>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<ineichen_perez> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::ineichen_perez_f32(30, 1.15, 3, 100, 1367);

=head2 clearness_index

B<In plain words.> Compares sunlight on level ground with sunlight before it enters the air. Use it to estimate the share of scattered light.

B<Call.> 

      my $result = clearness_index( $ghi, $zenith, $dni_extra );

C<clearness_index_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

B<Result.> Clearness index, dimensionless, capped at 1.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(clearness_index);

    my $result = clearness_index(800, 30, 1367);
    printf "%.6f\n", $result;

Output:

    0.675757

B<Method.> Uses a zenith cosine floor of 0.065 and caps the ratio.


=head2 clearness_index_f32

Single-precision twin of C<clearness_index>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<clearness_index> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::clearness_index_f32(800, 30, 1367);

=head2 erbs_diffuse_fraction

B<In plain words.> Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Erbs model.

B<Call.> 

      my $result = erbs_diffuse_fraction( $clearness_index );

C<erbs_diffuse_fraction_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<clearness_index>. Type: Number Unit: dimensionless Meaning: sunlight fraction relative to outside the atmosphere Limits: [0, 1].

B<Result.> Diffuse fraction, dimensionless.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(erbs_diffuse_fraction);

    my $result = erbs_diffuse_fraction(0.5);
    printf "%.6f\n", $result;

Output:

    0.659150

B<Method.> Uses the Erbs diffuse-fraction fit.


=head2 erbs_diffuse_fraction_f32

Single-precision twin of C<erbs_diffuse_fraction>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<erbs_diffuse_fraction> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::erbs_diffuse_fraction_f32(0.5);

=head2 erbs

B<In plain words.> Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Erbs model.

B<Call.> 

      my $result = erbs( $ghi, $zenith, $dni_extra );

C<erbs_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

B<Result.> C<Components> with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(erbs);

    my $result = erbs(800, 30, 1367);
    printf "ghi: %.6f\n", $result->{ghi};
    printf "dni: %.6f\n", $result->{dni};
    printf "dhi: %.6f\n", $result->{dhi};

Output:

    ghi: 800.000000
    dni: 660.797501
    dhi: 227.732578

B<Method.> Applies the Erbs diffuse fraction and the 87-degree direct-light cutoff.


=head2 erbs_f32

Single-precision twin of C<erbs>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<erbs> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::erbs_f32(800, 30, 1367);

=head2 boland_diffuse_fraction

B<In plain words.> Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Boland model.

B<Call.> 

      my $result = boland_diffuse_fraction( $clearness_index, $a, $b );

C<boland_diffuse_fraction_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<clearness_index>. Type: Number Unit: dimensionless Meaning: sunlight fraction relative to outside the atmosphere Limits: [0, 1].

C<a>. Type: Number Unit: dimensionless Meaning: model fit coefficient Limits: any finite value.

C<b>. Type: Number Unit: dimensionless Meaning: model fit coefficient Limits: any finite value.

B<Result.> Diffuse fraction, dimensionless.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(boland_diffuse_fraction);

    my $result = boland_diffuse_fraction(0.5, 8.6, 6.1);
    printf "%.6f\n", $result;

Output:

    1.000000

B<Method.> Uses the Boland diffuse-fraction fit.


=head2 boland_diffuse_fraction_f32

Single-precision twin of C<boland_diffuse_fraction>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<boland_diffuse_fraction> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::boland_diffuse_fraction_f32(0.5, 8.6, 6.1);

=head2 boland

B<In plain words.> Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Boland model.

B<Call.> 

      my $result = boland( $ghi, $zenith, $dni_extra, $a, $b );

C<boland_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

C<a>. Type: Number Unit: dimensionless Meaning: model fit coefficient Limits: any finite value.

C<b>. Type: Number Unit: dimensionless Meaning: model fit coefficient Limits: any finite value.

B<Result.> C<Components> with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(boland);

    my $result = boland(800, 30, 1367, 8.6, 6.1);
    printf "ghi: %.6f\n", $result->{ghi};
    printf "dni: %.6f\n", $result->{dni};
    printf "dhi: %.6f\n", $result->{dhi};

Output:

    ghi: 800.000000
    dni: 0.000000
    dhi: 800.000000

B<Method.> Applies the Boland diffuse fraction and the 87-degree direct-light cutoff.


=head2 boland_f32

Single-precision twin of C<boland>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<boland> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::boland_f32(800, 30, 1367, 8.6, 6.1);

=head2 orgill_hollands_diffuse_fraction

B<In plain words.> Estimates the share of sunlight that comes from the sky rather than straight from the Sun. Use it with an existing clearness index and the Orgill and Hollands model.

B<Call.> 

      my $result = orgill_hollands_diffuse_fraction( $clearness_index );

C<orgill_hollands_diffuse_fraction_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<clearness_index>. Type: Number Unit: dimensionless Meaning: sunlight fraction relative to outside the atmosphere Limits: [0, 1].

B<Result.> Diffuse fraction, dimensionless.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(orgill_hollands_diffuse_fraction);

    my $result = orgill_hollands_diffuse_fraction(0.5);
    printf "%.6f\n", $result;

Output:

    0.637000

B<Method.> Uses the Orgill and Hollands diffuse-fraction fit.


=head2 orgill_hollands_diffuse_fraction_f32

Single-precision twin of C<orgill_hollands_diffuse_fraction>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<orgill_hollands_diffuse_fraction> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::orgill_hollands_diffuse_fraction_f32(0.5);

=head2 orgill_hollands

B<In plain words.> Splits measured sunlight on level ground into direct and scattered parts. Use it when you have total sunlight but need both parts with the Orgill and Hollands model.

B<Call.> 

      my $result = orgill_hollands( $ghi, $zenith, $dni_extra );

C<orgill_hollands_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

B<Result.> C<Components> with ghi, dni and dhi in the input irradiance unit; at zenith at least 87 degrees dni is zero and dhi equals ghi.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(orgill_hollands);

    my $result = orgill_hollands(800, 30, 1367);
    printf "ghi: %.6f\n", $result->{ghi};
    printf "dni: %.6f\n", $result->{dni};
    printf "dhi: %.6f\n", $result->{dhi};

Output:

    ghi: 800.000000
    dni: 634.063343
    dhi: 250.885037

B<Method.> Applies the Orgill and Hollands diffuse fraction and the 87-degree direct-light cutoff.


=head2 orgill_hollands_f32

Single-precision twin of C<orgill_hollands>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<orgill_hollands> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::orgill_hollands_f32(800, 30, 1367);

=head2 closure_dni

B<In plain words.> Finds direct sunlight when total and scattered sunlight are known. Use it to fill a missing measurement.

B<Call.> 

      my $result = closure_dni( $ghi, $dhi, $zenith );

C<closure_dni_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered horizontal sunlight Limits: [0, ghi].

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

B<Result.> DNI in the input irradiance unit.

B<Errors.> An input breaks its stated rule, zenith is at least 90 degrees, or the result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(closure_dni);

    my $result = closure_dni(800, 100, 30);
    printf "%.6f\n", $result;

Output:

    808.290377

B<Method.> Solves the horizontal light balance for direct normal light.


=head2 closure_dni_f32

Single-precision twin of C<closure_dni>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<closure_dni> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::closure_dni_f32(800, 100, 30);

=head2 closure_ghi

B<In plain words.> Finds total sunlight on level ground from direct and scattered light. Use it to combine the two measured parts.

B<Call.> 

      my $result = closure_ghi( $dni, $dhi, $zenith );

C<closure_ghi_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<dni>. Type: Number Unit: W/m^2 Meaning: direct sunlight on a surface facing the Sun Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

B<Result.> GHI in the input irradiance unit.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(closure_ghi);

    my $result = closure_ghi(700, 100, 30);
    printf "%.6f\n", $result;

Output:

    706.217783

B<Method.> Adds scattered light to the nonnegative horizontal projection of direct light.


=head2 closure_ghi_f32

Single-precision twin of C<closure_ghi>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<closure_ghi> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::closure_ghi_f32(700, 100, 30);

=head2 closure_dhi

B<In plain words.> Finds scattered sunlight when total and direct sunlight are known. Use it to fill a missing measurement.

B<Call.> 

      my $result = closure_dhi( $ghi, $dni, $zenith );

C<closure_dhi_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<dni>. Type: Number Unit: W/m^2 Meaning: direct sunlight on a surface facing the Sun Limits: at least 0.

C<zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

B<Result.> DHI in the input irradiance unit.

B<Errors.> An input breaks its stated rule, the calculated scattered light is negative, or the result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(closure_dhi);

    my $result = closure_dhi(800, 700, 30);
    printf "%.6f\n", $result;

Output:

    193.782217

B<Method.> Subtracts the nonnegative horizontal projection of direct light from total light.


=head2 closure_dhi_f32

Single-precision twin of C<closure_dhi>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<closure_dhi> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::closure_dhi_f32(800, 700, 30);

=head2 clearsky_index

B<In plain words.> Compares measured sunlight with a clear-sky estimate. Use it to see how much clouds reduce sunlight.

B<Call.> 

      my $result = clearsky_index( $ghi, $clearsky_ghi, $max_index );

C<clearsky_index_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<clearsky_ghi>. Type: Number Unit: W/m^2 Meaning: modelled clear-sky horizontal sunlight Limits: at least 0.

C<max_index>. Type: Number Unit: dimensionless Meaning: upper limit for the returned ratio Limits: greater than 0.

B<Result.> Dimensionless ratio capped at max_index; zero if clearsky_ghi is zero.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(clearsky_index);

    my $result = clearsky_index(600, 800, 2);
    printf "%.6f\n", $result;

Output:

    0.750000

B<Method.> Divides measured GHI by clear-sky GHI and caps the ratio.


=head2 clearsky_index_f32

Single-precision twin of C<clearsky_index>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<clearsky_index> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::clearsky_index_f32(600, 800, 2);

=head2 airmass_kasten1966

B<In plain words.> Estimates how much air the sunlight crosses compared with a Sun straight overhead, with the Kasten 1966 fit. Use it as the air mass input of the DISC model.

B<Call.> 

      my $result = Math::RiceMath::Solar::airmass_kasten1966( $zenith );

C<airmass_kasten1966_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.
Call both by full name. The module does not export them.

B<Inputs.> Perl numbers, in this order.

C<zenith>. Type: Number Unit: degrees Meaning: angle of the Sun from vertical Limits: at least 0 and below 90.

B<Result.> Relative air mass, dimensionless, at least 1.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar;

    my $result = Math::RiceMath::Solar::airmass_kasten1966(60);
    printf "%.6f\n", $result;

Output:

    1.992764

B<Method.> Computes 1 / (cos z + 0.15 (93.885 - z)^-1.253) (Maxwell 1987).


=head2 airmass_kasten1966_f32

Single-precision twin of C<airmass_kasten1966>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<airmass_kasten1966> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::airmass_kasten1966_f32(60);

=head2 disc_kn

B<In plain words.> Gives the share of outside-air direct sunlight that reaches the ground in the DISC model. Use it when you already have the clearness index and the air mass.

B<Call.> 

      my $result = Math::RiceMath::Solar::disc_kn( $kt, $airmass );

C<disc_kn_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.
Call both by full name. The module does not export them.

B<Inputs.> Perl numbers, in this order.

C<kt>. Type: Number Unit: dimensionless Meaning: clearness index of the DISC model Limits: at least 0 and at most 1.

C<airmass>. Type: Number Unit: dimensionless Meaning: absolute air mass; above 12 is set to 12 Limits: greater than 0.

B<Result.> Direct beam transmittance, dimensionless, at least 0.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar;

    my $result = Math::RiceMath::Solar::disc_kn(0.5, 1.5);
    printf "%.6f\n", $result;

Output:

    0.160475

B<Method.> Kn = Knc - dKn from the DISC fit (Maxwell 1987).


=head2 disc_kn_f32

Single-precision twin of C<disc_kn>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<disc_kn> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::disc_kn_f32(0.5, 1.5);

=head2 disc

B<In plain words.> Splits measured sunlight on level ground into its direct beam part with the DISC model. Use it with hourly data when you want direct normal irradiance.

B<Call.> 

      my $result = Math::RiceMath::Solar::disc( $ghi, $zenith, $i0_normal, $airmass_absolute );

C<disc_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.
Call both by full name. The module does not export them.

B<Inputs.> Perl numbers, in this order.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<zenith>. Type: Number Unit: degrees Meaning: angle of the Sun from vertical Limits: at least 0 and below 90.

C<i0_normal>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

C<airmass_absolute>. Type: Number Unit: dimensionless Meaning: absolute air mass; above 12 is set to 12 Limits: greater than 0.

B<Result.> Direct normal irradiance in W/m^2, at least 0.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar;

    my $result = Math::RiceMath::Solar::disc(600, 40, 1361, 1.3);
    printf "%.6f\n", $result;

Output:

    333.365123

B<Method.> In = I0n Kn with Kt = GHI / (I0n cos Z) capped at 1.


=head2 disc_f32

Single-precision twin of C<disc>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<disc> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::disc_f32(600, 40, 1361, 1.3);

=head2 isotropic_sky_diffuse

B<In plain words.> Estimates scattered sky light on a sloped panel. Use it when you assume the sky is equally bright in every direction.

B<Call.> 

      my $result = Math::RiceMath::Solar::isotropic_sky_diffuse( $surface_tilt, $dhi );

C<isotropic_sky_diffuse_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

B<Result.> Sky diffuse irradiance on the panel, in the input irradiance unit.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::isotropic_sky_diffuse(20, 100);
    printf "%.6f\n", $result;

Output:

    96.984631

B<Method.> Uses the visible-sky share of a uniformly bright sky.

Single-precision example:

    my $result = Math::RiceMath::Solar::isotropic_sky_diffuse_f32(20, 100);

=head2 ground_diffuse

B<In plain words.> Estimates light that reflects from the ground onto a panel. Add it to the direct and sky light on the panel.

B<Call.> 

      my $result = Math::RiceMath::Solar::ground_diffuse( $surface_tilt, $ghi, $albedo );

C<ground_diffuse_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<albedo>. Type: Number Unit: dimensionless Meaning: fraction reflected by the ground Limits: [0, 1].

B<Result.> Ground-reflected irradiance on the panel, in the input irradiance unit.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::ground_diffuse(20, 800, 0.2);
    printf "%.6f\n", $result;

Output:

    4.824590

B<Method.> Uses ground reflection and the surface view of the ground.

Single-precision example:

    my $result = Math::RiceMath::Solar::ground_diffuse_f32(20, 800, 0.2);

=head2 beam_component

B<In plain words.> Finds direct sunlight power on a panel with a given slope and direction. Use it to account for light that strikes at an angle.

B<Call.> 

      my $result = Math::RiceMath::Solar::beam_component( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni );

C<beam_component_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<dni>. Type: Number Unit: W/m^2 Meaning: direct sunlight on a surface facing the Sun Limits: at least 0.

B<Result.> Beam irradiance on the panel, in the input irradiance unit; zero for light from behind.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::beam_component(20, 180, 30, 170, 700);
    printf "%.6f\n", $result;

Output:

    687.546808

B<Method.> Projects direct normal light onto the front of the panel.

Single-precision example:

    my $result = Math::RiceMath::Solar::beam_component_f32(20, 180, 30, 170, 700);

=head2 hay_davies_sky_diffuse

B<In plain words.> Estimates scattered sky light on a sloped panel with extra brightness around the Sun. Use it as the Hay and Davies alternative to a uniformly bright sky.

B<Call.> 

      my $result = Math::RiceMath::Solar::hay_davies_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $dhi, $dni_extra );

C<hay_davies_sky_diffuse_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<dni>. Type: Number Unit: W/m^2 Meaning: direct sunlight on a surface facing the Sun Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

B<Result.> Sky diffuse irradiance on the panel, in the input irradiance unit.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::hay_davies_sky_diffuse(20, 180, 30, 170, 700, 100, 1367);
    printf "%.6f\n", $result;

Output:

    105.398549

B<Method.> Uses the Hay and Davies sky-light model.

Single-precision example:

    my $result = Math::RiceMath::Solar::hay_davies_sky_diffuse_f32(20, 180, 30, 170, 700, 100, 1367);

=head2 reindl_sky_diffuse

B<In plain words.> Estimates scattered sky light on a sloped panel with extra brightness near the Sun and horizon. Use it as the Reindl alternative to a uniformly bright sky.

B<Call.> 

      my $result = Math::RiceMath::Solar::reindl_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $ghi, $dhi, $dni_extra );

C<reindl_sky_diffuse_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<dni>. Type: Number Unit: W/m^2 Meaning: direct sunlight on a surface facing the Sun Limits: at least 0.

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

B<Result.> Sky diffuse irradiance on the panel, in the input irradiance unit.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::reindl_sky_diffuse(20, 180, 30, 170, 700, 800, 100, 1367);
    printf "%.6f\n", $result;

Output:

    105.614244

B<Method.> Uses the Reindl sky-light model.

Single-precision example:

    my $result = Math::RiceMath::Solar::reindl_sky_diffuse_f32(20, 180, 30, 170, 700, 800, 100, 1367);

=head2 klucher_sky_diffuse

B<In plain words.> Estimates scattered sky light on a sloped panel with uneven sky brightness. Use it as the Klucher alternative to a uniformly bright sky.

B<Call.> 

      my $result = Math::RiceMath::Solar::klucher_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $ghi, $dhi );

C<klucher_sky_diffuse_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

B<Result.> Sky diffuse irradiance on the panel, in the input irradiance unit.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::klucher_sky_diffuse(20, 180, 30, 170, 800, 100);
    printf "%.6f\n", $result;

Output:

    109.056688

B<Method.> Uses the Klucher sky-light model.

Single-precision example:

    my $result = Math::RiceMath::Solar::klucher_sky_diffuse_f32(20, 180, 30, 170, 800, 100);

=head2 king_sky_diffuse

B<In plain words.> Estimates scattered sky light on a sloped panel with a correction based on Sun height. Use it as the King alternative to a uniformly bright sky.

B<Call.> 

      my $result = Math::RiceMath::Solar::king_sky_diffuse( $surface_tilt, $solar_zenith, $ghi, $dhi );

C<king_sky_diffuse_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<ghi>. Type: Number Unit: W/m^2 Meaning: all sunlight on a horizontal surface Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

B<Result.> Sky diffuse irradiance on the panel, in the input irradiance unit.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::king_sky_diffuse(20, 30, 800, 100);
    printf "%.6f\n", $result;

Output:

    104.703976

B<Method.> Uses the King sky-light model.

Single-precision example:

    my $result = Math::RiceMath::Solar::king_sky_diffuse_f32(20, 30, 800, 100);

=head2 perez_sky_diffuse

B<In plain words.> Estimates scattered sky light on a sloped panel with the Perez 1990 model. It splits the sky into eight clearness bins. Use it when you have DNI, DHI and air mass.

B<Call.> 

      my $result = Math::RiceMath::Solar::perez_sky_diffuse( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $dhi, $dni_extra, $airmass_absolute );

C<perez_sky_diffuse_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<dni>. Type: Number Unit: W/m^2 Meaning: direct sunlight on a surface facing the Sun Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

C<airmass_absolute>. Type: Number Unit: none Meaning: absolute air mass Limits: at least 0.

B<Result.> Sky diffuse irradiance on the panel, in W/m^2. A sum below 0 gives 0. A C<dhi> of 0 gives 0.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::perez_sky_diffuse(20, 180, 30, 170, 700, 100, 1367, 1.5);
    printf "%.6f\n", $result;

Output:

    110.047183

B<Method.> Uses the Perez 1990 sky-light model.

Single-precision example:

    my $result = Math::RiceMath::Solar::perez_sky_diffuse_f32(20, 180, 30, 170, 700, 100, 1367, 1.5);

=head2 perez_components

B<In plain words.> Gives the three parts of the Perez sky light on a sloped panel: the isotropic, circumsolar and horizon parts. The parts add up to the result of C<perez_sky_diffuse> before its clamp at 0.

B<Call.> 

      my $parts = Math::RiceMath::Solar::perez_components( $surface_tilt, $surface_azimuth, $solar_zenith, $solar_azimuth, $dni, $dhi, $dni_extra, $airmass_absolute );

C<perez_components_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<surface_tilt>. Type: Number Unit: degrees Meaning: surface slope Limits: [0, 180].

C<surface_azimuth>. Type: Number Unit: degrees eastward from north Meaning: surface direction Limits: [-360, 360].

C<solar_zenith>. Type: Number Unit: degrees from vertical Meaning: Sun position Limits: [0, 180].

C<solar_azimuth>. Type: Number Unit: degrees eastward from north Meaning: Sun direction Limits: [-360, 360].

C<dni>. Type: Number Unit: W/m^2 Meaning: direct sunlight on a surface facing the Sun Limits: at least 0.

C<dhi>. Type: Number Unit: W/m^2 Meaning: scattered sunlight on a horizontal surface Limits: at least 0.

C<dni_extra>. Type: Number Unit: W/m^2 Meaning: direct sunlight outside the atmosphere Limits: greater than 0.

C<airmass_absolute>. Type: Number Unit: none Meaning: absolute air mass Limits: at least 0.

B<Result.> A hash reference with the keys C<isotropic>, C<circumsolar> and C<horizon>, in W/m^2.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $parts = Math::RiceMath::Solar::perez_components(20, 180, 30, 170, 700, 100, 1367, 1.5);
    printf "%.6f %.6f %.6f\n", @{$parts}{qw(isotropic circumsolar horizon)};

Output:

    47.404263 57.980296 4.662624

B<Method.> Uses the Perez 1990 sky-light model.

Single-precision example:

    my $parts = Math::RiceMath::Solar::perez_components_f32(20, 180, 30, 170, 700, 100, 1367, 1.5);

=head2 ashrae_iam

B<In plain words.> Estimates how much light enters a panel when sunlight strikes at an angle. Use the ASHRAE model to adjust direct light for this loss.

B<Call.> 

      my $result = Math::RiceMath::Solar::ashrae_iam( $aoi, $b0 );

C<ashrae_iam_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<aoi>. Type: Number Unit: degrees from the surface normal Meaning: light entry angle Limits: [0, 180].

C<b0>. Type: Number Unit: dimensionless Meaning: angle-loss coefficient Limits: at least 0.

B<Result.> IAM, dimensionless; zero at AOI at least 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::ashrae_iam(45, 0.05);
    printf "%.6f\n", $result;

Output:

    0.979289

B<Method.> Uses the ASHRAE light-entry fit based on the incidence angle cosine.

Single-precision example:

    my $result = Math::RiceMath::Solar::ashrae_iam_f32(45, 0.05);

=head2 martin_ruiz_iam

B<In plain words.> Estimates how much light enters a panel when sunlight strikes at an angle. Use the Martin and Ruiz model to adjust direct light for this loss.

B<Call.> 

      my $result = Math::RiceMath::Solar::martin_ruiz_iam( $aoi, $a_r );

C<martin_ruiz_iam_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<aoi>. Type: Number Unit: degrees from the surface normal Meaning: light entry angle Limits: [0, 180].

C<a_r>. Type: Number Unit: dimensionless Meaning: angle-loss coefficient Limits: greater than 0.

B<Result.> IAM, dimensionless; zero at AOI at least 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::martin_ruiz_iam(45, 0.16);
    printf "%.6f\n", $result;

Output:

    0.989870

B<Method.> Uses the Martin and Ruiz angle-loss model.

Single-precision example:

    my $result = Math::RiceMath::Solar::martin_ruiz_iam_f32(45, 0.16);

=head2 physical_iam

B<In plain words.> Estimates how much light enters a panel when sunlight strikes at an angle. Use the physical glass model to adjust direct light for this loss.

B<Call.> 

      my $result = Math::RiceMath::Solar::physical_iam( $aoi, $n, $extinction, $thickness );

C<physical_iam_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<aoi>. Type: Number Unit: degrees from the surface normal Meaning: light entry angle Limits: [0, 180].

C<n>. Type: Number Unit: dimensionless Meaning: glass refractive index Limits: at least 1.

C<extinction>. Type: Number Unit: 1/m Meaning: glass light absorption rate Limits: at least 0.

C<thickness>. Type: Number Unit: m Meaning: glass thickness Limits: at least 0.

B<Result.> IAM, dimensionless; zero at AOI at least 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::physical_iam(45, 1.526, 4, 0.002);
    printf "%.6f\n", $result;

Output:

    0.987978

B<Method.> Combines Fresnel reflection at glass surfaces with Beer-Lambert absorption within the glass.

Single-precision example:

    my $result = Math::RiceMath::Solar::physical_iam_f32(45, 1.526, 4, 0.002);

=head2 schlick_iam

B<In plain words.> Estimates how much light enters a panel when sunlight strikes at an angle. Use the Schlick model to adjust direct light for this loss.

B<Call.> 

      my $result = Math::RiceMath::Solar::schlick_iam( $aoi );

C<schlick_iam_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<aoi>. Type: Number Unit: degrees from the surface normal Meaning: light entry angle Limits: [0, 180].

B<Result.> IAM, dimensionless; zero at AOI at least 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::schlick_iam(45);
    printf "%.6f\n", $result;

Output:

    0.997845

B<Method.> Uses the Schlick angle-loss model.

Single-precision example:

    my $result = Math::RiceMath::Solar::schlick_iam_f32(45);

=head2 sapm_iam

B<In plain words.> Estimates how much light enters a panel when sunlight strikes at an angle. Use the Sandia polynomial model to adjust direct light for this loss.

B<Call.> 

      my $result = Math::RiceMath::Solar::sapm_iam( $aoi, $b );

C<sapm_iam_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<aoi>. Type: Number Unit: degrees from the surface normal Meaning: light entry angle Limits: [0, 180].

C<b>. Type: Array reference of numbers Unit: six coefficients, all finite Meaning: coefficient i has units degrees raised to -i.

B<Result.> IAM, dimensionless; zero at AOI at least 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::sapm_iam(45, [1, -0.002, 0.0003, -0.00001, 2e-7, -1e-9]);
    printf "%.6f\n", $result;

Output:

    1.241847

B<Method.> Evaluates the six supplied Sandia coefficients as a polynomial in the incidence angle.

Single-precision example:

    my $result = Math::RiceMath::Solar::sapm_iam_f32(45, [1, -0.002, 0.0003, -0.00001, 2e-7, -1e-9]);

=head2 table_iam

B<In plain words.> Finds an angle loss factor from your own measurements. Use it when you have a table for the panel instead of model coefficients.

B<Call.> 

      my $result = Math::RiceMath::Solar::table_iam( $aoi, $angles, $values );

C<table_iam_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<aoi>. Type: Number Unit: degrees from the surface normal Meaning: light entry angle Limits: [0, 180].

C<angles>. Type: Array reference of numbers Unit: degrees Meaning: at least two strictly increasing table angles in [0, 90].

C<values>. Type: Array reference of numbers Unit: dimensionless Meaning: one finite nonnegative loss factor per angle.

B<Result.> IAM, dimensionless; uses the first or last value outside the table angle span, including beyond 90 degrees.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar ();

    my $result = Math::RiceMath::Solar::table_iam(45, [0, 30, 60, 90], [1, 0.98, 0.9, 0]);
    printf "%.6f\n", $result;

Output:

    0.940000

B<Method.> Uses straight-line interpolation between adjacent table points.

Single-precision example:

    my $result = Math::RiceMath::Solar::table_iam_f32(45, [0, 30, 60, 90], [1, 0.98, 0.9, 0]);

=head2 desoto_parameters

B<In plain words.> Finds the five single-diode model parameters of a module at one irradiance and cell temperature, from its reference values.

B<Call.>

      my $p = Math::RiceMath::Solar::desoto_parameters( $s, $t_cell, $alpha_sc, $a_ref, $il_ref, $i0_ref, $rsh_ref, $rs, $eg_ref, $deg_dt );

C<desoto_parameters_f32> takes the same arguments and returns single-precision values.

B<Inputs.> Ten Perl numbers: irradiance (W/m2), cell temperature (degrees C), short-circuit current coefficient (A/K), reference modified ideality factor (V), reference photocurrent (A), reference saturation current (A), reference shunt resistance (ohm), series resistance (ohm), band gap (eV) and band gap temperature coefficient (1/K).

B<Result.> An object with the methods C<il>, C<i0>, C<a>, C<rs> and C<rsh>.

B<Errors.> Perl throws an C<InvalidInput> error object for a bad input and a C<NoValue> error object when no finite result exists.

Single-precision example:

    my $p = Math::RiceMath::Solar::desoto_parameters_f32(1000, 25, 0.003, 1.8, 6, 1e-10, 300, 0.3, 1.121, -0.0002677);

=head2 current_at_voltage

B<In plain words.> Finds the module current at a given voltage.

B<Call.>

      my $i = Math::RiceMath::Solar::current_at_voltage( $v, $il, $i0, $a, $rs, $rsh );

C<current_at_voltage_f32> takes the same arguments and returns a single-precision number. Inputs are volts, amperes, amperes, volts, ohms and ohms. The result is in amperes. Errors are as for C<desoto_parameters>.

Single-precision example:

    my $i = Math::RiceMath::Solar::current_at_voltage_f32(30, 6, 1e-10, 1.8, 0.3, 300);

=head2 voltage_at_current

B<In plain words.> Finds the module voltage at a given current.

B<Call.>

      my $v = Math::RiceMath::Solar::voltage_at_current( $i, $il, $i0, $a, $rs, $rsh );

C<voltage_at_current_f32> takes the same arguments and returns a single-precision number. The result is in volts. Errors are as for C<desoto_parameters>.

Single-precision example:

    my $v = Math::RiceMath::Solar::voltage_at_current_f32(3, 6, 1e-10, 1.8, 0.3, 300);

=head2 open_circuit_voltage

B<In plain words.> Finds the module voltage at zero current.

B<Call.>

      my $v = Math::RiceMath::Solar::open_circuit_voltage( $il, $i0, $a, $rs, $rsh );

C<open_circuit_voltage_f32> takes the same arguments and returns a single-precision number. The result is in volts. Errors are as for C<desoto_parameters>.

Single-precision example:

    my $v = Math::RiceMath::Solar::open_circuit_voltage_f32(6, 1e-10, 1.8, 0.3, 300);

=head2 short_circuit_current

B<In plain words.> Finds the module current at zero voltage.

B<Call.>

      my $i = Math::RiceMath::Solar::short_circuit_current( $il, $i0, $a, $rs, $rsh );

C<short_circuit_current_f32> takes the same arguments and returns a single-precision number. The result is in amperes. Errors are as for C<desoto_parameters>.

Single-precision example:

    my $i = Math::RiceMath::Solar::short_circuit_current_f32(6, 1e-10, 1.8, 0.3, 300);

=head2 max_power_point

B<In plain words.> Finds the point of maximum power and the end points of the curve.

B<Call.>

      my $m = Math::RiceMath::Solar::max_power_point( $il, $i0, $a, $rs, $rsh );

C<max_power_point_f32> takes the same arguments and returns single-precision values. The result is an object with the methods C<v_mp>, C<i_mp>, C<p_mp>, C<i_sc>, C<v_oc> and C<fill_factor>. Errors are as for C<desoto_parameters>.

Single-precision example:

    my $m = Math::RiceMath::Solar::max_power_point_f32(6, 1e-10, 1.8, 0.3, 300);

=head2 sandia_module_temperature

B<In plain words.> Estimates how hot the panel back will get in sunlight. Use it to account for sunlight heating and wind cooling.

B<Call.> 

      my $result = sandia_module_temperature( $poa_global, $temp_air, $wind_speed, $a, $b );

C<sandia_module_temperature_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<poa_global>. Type: Number Unit: W/m^2 Meaning: all sunlight on the panel Limits: at least 0.

C<temp_air>. Type: Number Unit:  degreesC Meaning: surrounding air temperature Limits: any finite value.

C<wind_speed>. Type: Number Unit: m/s Meaning: wind speed Limits: at least 0.

C<a>. Type: Number Unit: logarithmic fit coefficient Meaning: any finite value Limits: a + b  x  wind_speed is dimensionless.

C<b>. Type: Number Unit: s/m Meaning: wind fit coefficient Limits: any finite value.

B<Result.> Temperature in  degreesC.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(sandia_module_temperature);

    my $result = sandia_module_temperature(800, 20, 2, -3.47, -0.0594);
    printf "%.6f\n", $result;

Output:

    42.105175

B<Method.> Uses the Sandia module model.


=head2 sandia_module_temperature_f32

Single-precision twin of C<sandia_module_temperature>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<sandia_module_temperature> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::sandia_module_temperature_f32(800, 20, 2, -3.47, -0.0594);

=head2 sandia_cell_temperature

B<In plain words.> Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

B<Call.> 

      my $result = sandia_cell_temperature( $poa_global, $temp_air, $wind_speed, $a, $b, $delta_t );

C<sandia_cell_temperature_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<poa_global>. Type: Number Unit: W/m^2 Meaning: all sunlight on the panel Limits: at least 0.

C<temp_air>. Type: Number Unit:  degreesC Meaning: surrounding air temperature Limits: any finite value.

C<wind_speed>. Type: Number Unit: m/s Meaning: wind speed Limits: at least 0.

C<a>. Type: Number Unit: logarithmic fit coefficient Meaning: any finite value Limits: a + b  x  wind_speed is dimensionless.

C<b>. Type: Number Unit: s/m Meaning: wind fit coefficient Limits: any finite value.

C<delta_t>. Type: Number Unit:  degreesC Meaning: cell minus module temperature at 1000 W/m^2 Limits: any finite value.

B<Result.> Temperature in  degreesC.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(sandia_cell_temperature);

    my $result = sandia_cell_temperature(800, 20, 2, -3.47, -0.0594, 3);
    printf "%.6f\n", $result;

Output:

    44.505175

B<Method.> Uses the Sandia module model with the cell temperature offset.


=head2 sandia_cell_temperature_f32

Single-precision twin of C<sandia_cell_temperature>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<sandia_cell_temperature> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::sandia_cell_temperature_f32(800, 20, 2, -3.47, -0.0594, 3);

=head2 faiman_temperature

B<In plain words.> Estimates how hot the panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

B<Call.> 

      my $result = faiman_temperature( $poa_global, $temp_air, $wind_speed, $u0, $u1 );

C<faiman_temperature_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<poa_global>. Type: Number Unit: W/m^2 Meaning: all sunlight on the panel Limits: at least 0.

C<temp_air>. Type: Number Unit:  degreesC Meaning: surrounding air temperature Limits: any finite value.

C<wind_speed>. Type: Number Unit: m/s Meaning: wind speed Limits: at least 0.

C<u0>. Type: Number Unit: W/(m^2 * K) Meaning: heat loss without wind Limits: greater than 0.

C<u1>. Type: Number Unit: W/(m^2 * K) per m/s Meaning: added heat loss from wind Limits: at least 0.

B<Result.> Temperature in  degreesC.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(faiman_temperature);

    my $result = faiman_temperature(800, 20, 2, 25, 6.84);
    printf "%.6f\n", $result;

Output:

    40.682523

B<Method.> Uses the Faiman heat-loss model.


=head2 faiman_temperature_f32

Single-precision twin of C<faiman_temperature>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<faiman_temperature> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::faiman_temperature_f32(800, 20, 2, 25, 6.84);

=head2 pvsyst_temperature

B<In plain words.> Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

B<Call.> 

      my $result = pvsyst_temperature( $poa_global, $temp_air, $wind_speed, $u_c, $u_v, $module_efficiency, $alpha_absorption );

C<pvsyst_temperature_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<poa_global>. Type: Number Unit: W/m^2 Meaning: all sunlight on the panel Limits: at least 0.

C<temp_air>. Type: Number Unit:  degreesC Meaning: surrounding air temperature Limits: any finite value.

C<wind_speed>. Type: Number Unit: m/s Meaning: wind speed Limits: at least 0.

C<u_c>. Type: Number Unit: W/(m^2 * K) Meaning: heat loss without wind Limits: greater than 0.

C<u_v>. Type: Number Unit: W/(m^2 * K) per m/s Meaning: added heat loss from wind Limits: at least 0.

C<module_efficiency>. Type: Number Unit: dimensionless Meaning: fraction converted to electricity Limits: [0, 1).

C<alpha_absorption>. Type: Number Unit: dimensionless Meaning: fraction of light absorbed Limits: [0, 1].

B<Result.> Temperature in  degreesC.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(pvsyst_temperature);

    my $result = pvsyst_temperature(800, 20, 2, 29, 0, 0.15, 0.9);
    printf "%.6f\n", $result;

Output:

    41.103448

B<Method.> Uses the PVsyst heat balance.


=head2 pvsyst_temperature_f32

Single-precision twin of C<pvsyst_temperature>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<pvsyst_temperature> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::pvsyst_temperature_f32(800, 20, 2, 29, 0, 0.15, 0.9);

=head2 ross_temperature

B<In plain words.> Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

B<Call.> 

      my $result = ross_temperature( $poa_global, $temp_air, $noct );

C<ross_temperature_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<poa_global>. Type: Number Unit: W/m^2 Meaning: all sunlight on the panel Limits: at least 0.

C<temp_air>. Type: Number Unit:  degreesC Meaning: surrounding air temperature Limits: any finite value.

C<noct>. Type: Number Unit:  degreesC Meaning: nominal operating cell temperature Limits: greater than 20, with a finite difference from 20.

B<Result.> Temperature in  degreesC.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(ross_temperature);

    my $result = ross_temperature(800, 20, 45);
    printf "%.6f\n", $result;

Output:

    45.000000

B<Method.> Uses the Ross NOCT model.


=head2 ross_temperature_f32

Single-precision twin of C<ross_temperature>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<ross_temperature> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::ross_temperature_f32(800, 20, 45);

=head2 noct_simple_temperature

B<In plain words.> Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating with a panel temperature rating.

B<Call.> 

      my $result = noct_simple_temperature( $poa_global, $temp_air, $noct, $module_efficiency, $transmittance_absorptance );

C<noct_simple_temperature_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<poa_global>. Type: Number Unit: W/m^2 Meaning: all sunlight on the panel Limits: at least 0.

C<temp_air>. Type: Number Unit:  degreesC Meaning: surrounding air temperature Limits: any finite value.

C<noct>. Type: Number Unit:  degreesC Meaning: nominal operating cell temperature Limits: greater than 20, with a finite difference from 20.

C<module_efficiency>. Type: Number Unit: dimensionless Meaning: fraction converted to electricity Limits: [0, 1).

C<transmittance_absorptance>. Type: Number Unit: dimensionless Meaning: combined glass transmission and cell absorption Limits: [T::MIN_POSITIVE, 1].

B<Result.> Temperature in  degreesC.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(noct_simple_temperature);

    my $result = noct_simple_temperature(800, 20, 45, 0.15, 0.9);
    printf "%.6f\n", $result;

Output:

    40.833333

B<Method.> Uses the simple NOCT heat balance.


=head2 noct_simple_temperature_f32

Single-precision twin of C<noct_simple_temperature>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<noct_simple_temperature> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::noct_simple_temperature_f32(800, 20, 45, 0.15, 0.9);

=head2 generic_linear_temperature

B<In plain words.> Estimates how hot the cells inside a panel will get in sunlight. Use it to account for sunlight heating and wind cooling.

B<Call.> 

      my $result = generic_linear_temperature( $poa_global, $temp_air, $wind_speed, $u_const, $du_wind, $module_efficiency, $absorptance );

C<generic_linear_temperature_f32> takes the same arguments, rounds them to single precision and returns single-precision numbers.

B<Inputs.> Perl numbers, in this order.

C<poa_global>. Type: Number Unit: W/m^2 Meaning: all sunlight on the panel Limits: at least 0.

C<temp_air>. Type: Number Unit:  degreesC Meaning: surrounding air temperature Limits: any finite value.

C<wind_speed>. Type: Number Unit: m/s Meaning: wind speed Limits: at least 0.

C<u_const>. Type: Number Unit: W/(m^2 * K) Meaning: heat loss without wind Limits: greater than 0.

C<du_wind>. Type: Number Unit: W/(m^2 * K) per m/s Meaning: added heat loss from wind Limits: at least 0.

C<module_efficiency>. Type: Number Unit: dimensionless Meaning: fraction converted to electricity Limits: [0, 1).

C<absorptance>. Type: Number Unit: dimensionless Meaning: fraction absorbed Limits: [T::MIN_POSITIVE, 1].

B<Result.> Temperature in  degreesC.

B<Errors.> An input breaks its stated rule, or a calculated result is not finite. Perl throws an C<InvalidInput> error object for a bad input. Its C<field> method names the input to correct. Perl throws a C<NoValue> error object when the inputs are valid but no finite result exists. See Errors for the full class names.

B<Example.> 

    use 5.020;
    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(generic_linear_temperature);

    my $result = generic_linear_temperature(800, 20, 2, 25, 6.84, 0.15, 0.9);
    printf "%.6f\n", $result;

Output:

    35.511892

B<Method.> Uses the linear absorbed-power heat balance.


=head2 generic_linear_temperature_f32

Single-precision twin of C<generic_linear_temperature>.
It takes the same arguments, rounds them to single precision and returns single-precision numbers.
See C<generic_linear_temperature> for the inputs, limits and errors.

Single-precision example:

    my $result = Math::RiceMath::Solar::generic_linear_temperature_f32(800, 20, 2, 25, 6.84, 0.15, 0.9);

=head2 delta_t

Call C<Math::RiceMath::Solar::delta_t($year)> for TT minus UT in seconds.
The decimal year must be finite and in [-2000, 6000]. Future values are predictions.
An invalid year throws C<Math::RiceMath::Solar::Error::InvalidInput> with field C<year>.
A nonfinite result throws C<Math::RiceMath::Solar::Error::NoValue>.
This function is called by its full name.

    printf "%.2f\n", Math::RiceMath::Solar::delta_t(2000.0);

Output: C<63.86>.

=head2 delta_t_f32

Call C<Math::RiceMath::Solar::delta_t_f32($year)> to round the input and
compute in single precision. Units, range, errors and result are those of C<delta_t>.
This function is called by its full name.


=head2 panel_energy_day

    panel_energy_day(year, month, day, utc_offset_hours, site, panel, sky, steps)

=head2 Native bulk summaries

Call C<function_id(name)> to resolve a scalar bulk function. C<call_stats(name,
inputs, first_row)> takes an array of input arrays (one value broadcasts), and
returns a hash with C<values>, C<status>, and C<stats>. The optional first row
number defaults to zero. Statistics describe successful results, excluding failed
rows. C<stats> retains native merge state and has C<count>, C<failed>, C<mean>,
C<std_dev>, C<min>, C<max>, C<min_row>, and C<max_row> accessors. This interface
requests summary statistics. C<stats_merge(destination, source)> adds summaries
and returns the destination. Both functions call the native C statistics API.

=head1 ERRORS

When a call fails, the module throws an error object.
Its class is a subclass of C<Math::RiceMath::Solar::Error>.

=over 4

=item Math::RiceMath::Solar::Error::InvalidInput

An input breaks its rule.
The C<field> method names the input to correct.

=item Math::RiceMath::Solar::Error::NoValue

The inputs are valid, but no finite result exists.

=item Math::RiceMath::Solar::Error::NullPointer

A fault inside the library.
It is rare.

=item Math::RiceMath::Solar::Error::Panic

A fault inside the library.
It is rare.

=item Math::RiceMath::Solar::Error::UnknownError

A fault inside the library.
It is rare.

=item Math::RiceMath::Solar::Error::LibraryNotFound

The shared library is missing.
Its message names the default path and the C<RICEMATH_SOLAR_LIB> setting.
It has a message but no native details.

=back

Each native error object has these methods:

=over 4

=item status

The C code.
The kind is in the low byte.

=item kind, kind_name

The kind as a number and as text, for example C<invalid_input> or C<no_value>.

=item field

The name of the input that failed.
For a site, it names the field inside the site.

=item reason

The cause, in words.

=item position

The zero-based index of the argument, or C<undef>.

=item expected, found, index, expected_value, found_value

Details.
Each gives C<undef> when the library has no such detail.

=item throw

Raises the object.
The object turns into its message when you print it.

=back

A wrong count of arguments or a wrong container type can raise an ordinary Perl error with no native details.
See L<Math::RiceMath::Solar::Error> for the class.

To catch an error, use C<eval>.
Copy C<$@> at once.
Check the class with C<isa>.
Throw again any error that you do not expect:

    use strict;
    use warnings;
    use Math::RiceMath::Solar qw(masking_angle);

    my $value = eval { masking_angle( 20, 2, 0.5 ) };
    if ( !defined $value ) {
        my $error = $@;
        die $error if !ref $error || !$error->isa('Math::RiceMath::Solar::Error');
        printf "%s, %s\n", $error->kind_name, $error->field;
    }

This prints C<invalid_input, gcr>.

=head1 NUMBER TYPES AND ACCURACY

=over 4

=item *

A number you pass is a Perl number.
The module sends it to the library as a double-precision number (64 bits).

=item *

A C<_f32> call rounds each input to a single-precision number (32 bits).
Its results are single-precision values, shown as Perl numbers.

=item *

A result that has several values is a hash reference.
Its keys are the field names that each function section gives.

=item *

C<backtrack> in C<tracker_rotation> is a number.
0 means false and any other value means true.

=item *

A site is a hash reference with six keys: C<latitude>, C<longitude>, C<elevation>, C<pressure>, C<temperature> and C<atmospheric_refraction>.
A geocentric value is the hash reference that C<spa_geocentric> returns.

=item *

C<sapm_iam> takes an array reference of six numbers.
C<table_iam> takes two array references of the same length.

=back

The Rust core does all calculations.
The Perl results keep the exact bits of the C library results, including the C<_f32> calls.
A replay test checks this against native results.

The validation report of the core compares 2941 double-precision rows and 1994 single-precision rows with reference values.
The references come from independent calculations, for example the mpmath library at 70 digits.
The report covers 25 functions.
It gives the error of each row as a multiple of the machine epsilon times the size of the values.
The largest such error is 82.17 for double precision and 70.56 for single precision.
This is not an error in degrees.
It is not one bound for all inputs.
Read the validation report at L<https://github.com/ricemath/ricemath-solar/blob/main/docs/validation-report.json>.

=head1 SEE ALSO

L<Math::RiceMath::Solar::Error>, L<Math::RiceMath::Solar::FFI>, L<Math::RiceMath>, L<FFI::Platypus>

Full Perl guide: L<https://github.com/ricemath/ricemath-solar/blob/HEAD/docs/perl.md>

Project site: L<https://ricemath.com/>

=head1 SUPPORT

Report a fault or ask a question on the issues page: L<https://github.com/ricemath/ricemath-solar/issues>

Read this documentation online: L<https://metacpan.org/pod/Math::RiceMath::Solar>

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright Kevin J. Rice.
See L<https://justanyone.com>.

This library is free software.
You can use it under the terms of MIT OR Apache-2.0.

=cut
