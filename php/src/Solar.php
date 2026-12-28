<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
// Change the headers or the generator, then run the generator again.

declare(strict_types=1);

namespace RiceMath\Solar;

/** One static method for each C function of the three headers. */
final class Solar
{
    /** Call the C function `rm_solar_julian_day`. */
    public static function julianDay(int $year, int $month, float $day): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_julian_day($year, $month, $day, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_unix_to_julian_day`. */
    public static function unixToJulianDay(float $seconds): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_unix_to_julian_day($seconds, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_spa_geocentric`. */
    public static function spaGeocentric(float $jd, float $deltaT): Geocentric
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_geocentric');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_spa_geocentric($jd, $deltaT, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Geocentric::fromC($out);
    }

    /** Call the C function `rm_solar_spa_topocentric`. */
    public static function spaTopocentric(Geocentric $geocentric, Site $site): Topocentric
    {
        $f = Library::ffi();
        $c_geocentric = $f->new('rm_solar_geocentric');
        $geocentric->fillC($c_geocentric);
        $c_site = $f->new('rm_solar_site');
        $site->fillC($c_site);
        $out = $f->new('rm_solar_topocentric');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_spa_topocentric(\FFI::addr($c_geocentric), \FFI::addr($c_site), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Topocentric::fromC($out);
    }

    /** Call the C function `rm_solar_solar_position`. */
    public static function solarPosition(float $jd, float $deltaT, Site $site): Topocentric
    {
        $f = Library::ffi();
        $c_site = $f->new('rm_solar_site');
        $site->fillC($c_site);
        $out = $f->new('rm_solar_topocentric');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_solar_position($jd, $deltaT, \FFI::addr($c_site), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Topocentric::fromC($out);
    }

    /** Call the C function `rm_solar_panel_energy_day`. */
    public static function panelEnergyDay(int $year, int $month, int $day, float $utcOffsetHours, Site $site, Panel $panel, ClearSky $sky, int $steps): PanelEnergyDayRecord
    {
        $f = Library::ffi();
        $c_site = $f->new('rm_solar_site');
        $site->fillC($c_site);
        $c_panel = $f->new('rm_solar_panel');
        $panel->fillC($c_panel);
        $c_sky = $f->new('rm_solar_clear_sky');
        $sky->fillC($c_sky);
        $out = $f->new('rm_solar_panel_energy_day_record');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_panel_energy_day($year, $month, $day, $utcOffsetHours, \FFI::addr($c_site), \FFI::addr($c_panel), \FFI::addr($c_sky), $steps, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return PanelEnergyDayRecord::fromC($out);
    }

    /** Call the C function `rm_solar_cos_angle_of_incidence`. */
    public static function cosAngleOfIncidence(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_cos_angle_of_incidence($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_cos_angle_of_incidence_f32`. */
    public static function cosAngleOfIncidenceF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_cos_angle_of_incidence_f32($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_relative_air_mass`. */
    public static function relativeAirMass(float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_relative_air_mass($zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_relative_air_mass_f32`. */
    public static function relativeAirMassF32(float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_relative_air_mass_f32($zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_absolute_air_mass`. */
    public static function absoluteAirMass(float $relativeAirMass, float $pressure): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_absolute_air_mass($relativeAirMass, $pressure, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_absolute_air_mass_f32`. */
    public static function absoluteAirMassF32(float $relativeAirMass, float $pressure): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_absolute_air_mass_f32($relativeAirMass, $pressure, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_extraterrestrial_irradiance`. */
    public static function extraterrestrialIrradiance(float $dayOfYear, float $solarConstant): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_extraterrestrial_irradiance($dayOfYear, $solarConstant, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_extraterrestrial_irradiance_f32`. */
    public static function extraterrestrialIrradianceF32(float $dayOfYear, float $solarConstant): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_extraterrestrial_irradiance_f32($dayOfYear, $solarConstant, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_haurwitz_ghi`. */
    public static function haurwitzGhi(float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_haurwitz_ghi($zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_haurwitz_ghi_f32`. */
    public static function haurwitzGhiF32(float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_haurwitz_ghi_f32($zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_ineichen_perez`. */
    public static function ineichenPerez(float $zenith, float $airMass, float $linkeTurbidity, float $altitude, float $dniExtra): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ineichen_perez($zenith, $airMass, $linkeTurbidity, $altitude, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_ineichen_perez_f32`. */
    public static function ineichenPerezF32(float $zenith, float $airMass, float $linkeTurbidity, float $altitude, float $dniExtra): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ineichen_perez_f32($zenith, $airMass, $linkeTurbidity, $altitude, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_clearness_index`. */
    public static function clearnessIndex(float $ghi, float $zenith, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearness_index($ghi, $zenith, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_clearness_index_f32`. */
    public static function clearnessIndexF32(float $ghi, float $zenith, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearness_index_f32($ghi, $zenith, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_airmass_kasten1966`. */
    public static function airmassKasten1966(float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_airmass_kasten1966($zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_airmass_kasten1966_f32`. */
    public static function airmassKasten1966F32(float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_airmass_kasten1966_f32($zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_disc_kn`. */
    public static function discKn(float $kt, float $airmass): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_disc_kn($kt, $airmass, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_disc_kn_f32`. */
    public static function discKnF32(float $kt, float $airmass): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_disc_kn_f32($kt, $airmass, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_disc`. */
    public static function disc(float $ghi, float $zenith, float $i0Normal, float $airmassAbsolute): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_disc($ghi, $zenith, $i0Normal, $airmassAbsolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_disc_f32`. */
    public static function discF32(float $ghi, float $zenith, float $i0Normal, float $airmassAbsolute): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_disc_f32($ghi, $zenith, $i0Normal, $airmassAbsolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_erbs_diffuse_fraction`. */
    public static function erbsDiffuseFraction(float $clearnessIndex): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs_diffuse_fraction($clearnessIndex, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_erbs_diffuse_fraction_f32`. */
    public static function erbsDiffuseFractionF32(float $clearnessIndex): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs_diffuse_fraction_f32($clearnessIndex, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_erbs`. */
    public static function erbs(float $ghi, float $zenith, float $dniExtra): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs($ghi, $zenith, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_erbs_f32`. */
    public static function erbsF32(float $ghi, float $zenith, float $dniExtra): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs_f32($ghi, $zenith, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_isotropic_sky_diffuse`. */
    public static function isotropicSkyDiffuse(float $surfaceTilt, float $dhi): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_isotropic_sky_diffuse($surfaceTilt, $dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_isotropic_sky_diffuse_f32`. */
    public static function isotropicSkyDiffuseF32(float $surfaceTilt, float $dhi): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_isotropic_sky_diffuse_f32($surfaceTilt, $dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_ground_diffuse`. */
    public static function groundDiffuse(float $surfaceTilt, float $ghi, float $albedo): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ground_diffuse($surfaceTilt, $ghi, $albedo, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_ground_diffuse_f32`. */
    public static function groundDiffuseF32(float $surfaceTilt, float $ghi, float $albedo): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ground_diffuse_f32($surfaceTilt, $ghi, $albedo, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_beam_component`. */
    public static function beamComponent(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_beam_component($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_beam_component_f32`. */
    public static function beamComponentF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_beam_component_f32($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_hay_davies_sky_diffuse`. */
    public static function hayDaviesSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hay_davies_sky_diffuse($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $dhi, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_hay_davies_sky_diffuse_f32`. */
    public static function hayDaviesSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hay_davies_sky_diffuse_f32($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $dhi, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_ashrae_iam`. */
    public static function ashraeIam(float $aoi, float $b0): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ashrae_iam($aoi, $b0, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_ashrae_iam_f32`. */
    public static function ashraeIamF32(float $aoi, float $b0): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ashrae_iam_f32($aoi, $b0, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_martin_ruiz_iam`. */
    public static function martinRuizIam(float $aoi, float $aR): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_martin_ruiz_iam($aoi, $aR, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_martin_ruiz_iam_f32`. */
    public static function martinRuizIamF32(float $aoi, float $aR): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_martin_ruiz_iam_f32($aoi, $aR, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_physical_iam`. */
    public static function physicalIam(float $aoi, float $n, float $extinction, float $thickness): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_physical_iam($aoi, $n, $extinction, $thickness, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_physical_iam_f32`. */
    public static function physicalIamF32(float $aoi, float $n, float $extinction, float $thickness): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_physical_iam_f32($aoi, $n, $extinction, $thickness, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_sandia_module_temperature`. */
    public static function sandiaModuleTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_module_temperature($poaGlobal, $tempAir, $windSpeed, $a, $b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_sandia_module_temperature_f32`. */
    public static function sandiaModuleTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_module_temperature_f32($poaGlobal, $tempAir, $windSpeed, $a, $b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_sandia_cell_temperature`. */
    public static function sandiaCellTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b, float $deltaT): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_cell_temperature($poaGlobal, $tempAir, $windSpeed, $a, $b, $deltaT, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_sandia_cell_temperature_f32`. */
    public static function sandiaCellTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $a, float $b, float $deltaT): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_cell_temperature_f32($poaGlobal, $tempAir, $windSpeed, $a, $b, $deltaT, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_faiman_temperature`. */
    public static function faimanTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $u0, float $u1): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_faiman_temperature($poaGlobal, $tempAir, $windSpeed, $u0, $u1, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_faiman_temperature_f32`. */
    public static function faimanTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $u0, float $u1): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_faiman_temperature_f32($poaGlobal, $tempAir, $windSpeed, $u0, $u1, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_pvsyst_temperature`. */
    public static function pvsystTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $uC, float $uV, float $moduleEfficiency, float $alphaAbsorption): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_pvsyst_temperature($poaGlobal, $tempAir, $windSpeed, $uC, $uV, $moduleEfficiency, $alphaAbsorption, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_pvsyst_temperature_f32`. */
    public static function pvsystTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $uC, float $uV, float $moduleEfficiency, float $alphaAbsorption): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_pvsyst_temperature_f32($poaGlobal, $tempAir, $windSpeed, $uC, $uV, $moduleEfficiency, $alphaAbsorption, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_delta_t`. */
    public static function deltaT(float $year): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_delta_t($year, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_delta_t_f32`. */
    public static function deltaTF32(float $year): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_delta_t_f32($year, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_desoto_parameters`. */
    public static function desotoParameters(float $s, float $tCell, float $alphaSc, float $aRef, float $ilRef, float $i0Ref, float $rshRef, float $rs, float $egRef, float $degDt): Desoto
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_desoto');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_desoto_parameters($s, $tCell, $alphaSc, $aRef, $ilRef, $i0Ref, $rshRef, $rs, $egRef, $degDt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Desoto::fromC($out);
    }

    /** Call the C function `rm_solar_desoto_parameters_f32`. */
    public static function desotoParametersF32(float $s, float $tCell, float $alphaSc, float $aRef, float $ilRef, float $i0Ref, float $rshRef, float $rs, float $egRef, float $degDt): Desoto
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_desoto_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_desoto_parameters_f32($s, $tCell, $alphaSc, $aRef, $ilRef, $i0Ref, $rshRef, $rs, $egRef, $degDt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Desoto::fromC($out);
    }

    /** Call the C function `rm_solar_current_at_voltage`. */
    public static function currentAtVoltage(float $v, float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_current_at_voltage($v, $il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_current_at_voltage_f32`. */
    public static function currentAtVoltageF32(float $v, float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_current_at_voltage_f32($v, $il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_voltage_at_current`. */
    public static function voltageAtCurrent(float $i, float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_voltage_at_current($i, $il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_voltage_at_current_f32`. */
    public static function voltageAtCurrentF32(float $i, float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_voltage_at_current_f32($i, $il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_open_circuit_voltage`. */
    public static function openCircuitVoltage(float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_open_circuit_voltage($il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_open_circuit_voltage_f32`. */
    public static function openCircuitVoltageF32(float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_open_circuit_voltage_f32($il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_short_circuit_current`. */
    public static function shortCircuitCurrent(float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_short_circuit_current($il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_short_circuit_current_f32`. */
    public static function shortCircuitCurrentF32(float $il, float $i0, float $a, float $rs, float $rsh): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_short_circuit_current_f32($il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_max_power_point`. */
    public static function maxPowerPoint(float $il, float $i0, float $a, float $rs, float $rsh): MaxPower
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_max_power');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_max_power_point($il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MaxPower::fromC($out);
    }

    /** Call the C function `rm_solar_max_power_point_f32`. */
    public static function maxPowerPointF32(float $il, float $i0, float $a, float $rs, float $rsh): MaxPower
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_max_power_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_max_power_point_f32($il, $i0, $a, $rs, $rsh, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MaxPower::fromC($out);
    }

    /** Call the C function `rm_solar_error_kind`. */
    public static function errorKind(int $code): int
    {
        return Library::ffi()->rm_solar_error_kind($code);
    }

    /** Call the C function `rm_solar_error_kind_name`. */
    public static function errorKindName(int $code): string
    {
        return \FFI::string(Library::ffi()->rm_solar_error_kind_name($code));
    }

    /** Call the C function `rm_solar_version`. */
    public static function version(): string
    {
        return \FFI::string(Library::ffi()->rm_solar_version());
    }

    /** Call the C function `rm_solar_ross_temperature`. */
    public static function rossTemperature(float $poaGlobal, float $tempAir, float $noct): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ross_temperature($poaGlobal, $tempAir, $noct, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_ross_temperature_f32`. */
    public static function rossTemperatureF32(float $poaGlobal, float $tempAir, float $noct): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ross_temperature_f32($poaGlobal, $tempAir, $noct, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_noct_simple_temperature`. */
    public static function noctSimpleTemperature(float $poaGlobal, float $tempAir, float $noct, float $moduleEfficiency, float $transmittanceAbsorptance): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_noct_simple_temperature($poaGlobal, $tempAir, $noct, $moduleEfficiency, $transmittanceAbsorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_noct_simple_temperature_f32`. */
    public static function noctSimpleTemperatureF32(float $poaGlobal, float $tempAir, float $noct, float $moduleEfficiency, float $transmittanceAbsorptance): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_noct_simple_temperature_f32($poaGlobal, $tempAir, $noct, $moduleEfficiency, $transmittanceAbsorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_generic_linear_temperature`. */
    public static function genericLinearTemperature(float $poaGlobal, float $tempAir, float $windSpeed, float $uConst, float $duWind, float $moduleEfficiency, float $absorptance): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_generic_linear_temperature($poaGlobal, $tempAir, $windSpeed, $uConst, $duWind, $moduleEfficiency, $absorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_generic_linear_temperature_f32`. */
    public static function genericLinearTemperatureF32(float $poaGlobal, float $tempAir, float $windSpeed, float $uConst, float $duWind, float $moduleEfficiency, float $absorptance): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_generic_linear_temperature_f32($poaGlobal, $tempAir, $windSpeed, $uConst, $duWind, $moduleEfficiency, $absorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_boland_diffuse_fraction`. */
    public static function bolandDiffuseFraction(float $clearnessIndex, float $a, float $b): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland_diffuse_fraction($clearnessIndex, $a, $b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_boland_diffuse_fraction_f32`. */
    public static function bolandDiffuseFractionF32(float $clearnessIndex, float $a, float $b): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland_diffuse_fraction_f32($clearnessIndex, $a, $b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_boland`. */
    public static function boland(float $ghi, float $zenith, float $dniExtra, float $a, float $b): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland($ghi, $zenith, $dniExtra, $a, $b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_boland_f32`. */
    public static function bolandF32(float $ghi, float $zenith, float $dniExtra, float $a, float $b): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland_f32($ghi, $zenith, $dniExtra, $a, $b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_orgill_hollands_diffuse_fraction`. */
    public static function orgillHollandsDiffuseFraction(float $clearnessIndex): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands_diffuse_fraction($clearnessIndex, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_orgill_hollands_diffuse_fraction_f32`. */
    public static function orgillHollandsDiffuseFractionF32(float $clearnessIndex): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands_diffuse_fraction_f32($clearnessIndex, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_orgill_hollands`. */
    public static function orgillHollands(float $ghi, float $zenith, float $dniExtra): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands($ghi, $zenith, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_orgill_hollands_f32`. */
    public static function orgillHollandsF32(float $ghi, float $zenith, float $dniExtra): Components
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_components_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands_f32($ghi, $zenith, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return Components::fromC($out);
    }

    /** Call the C function `rm_solar_closure_dni`. */
    public static function closureDni(float $ghi, float $dhi, float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dni($ghi, $dhi, $zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_closure_dni_f32`. */
    public static function closureDniF32(float $ghi, float $dhi, float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dni_f32($ghi, $dhi, $zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_closure_ghi`. */
    public static function closureGhi(float $dni, float $dhi, float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_ghi($dni, $dhi, $zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_closure_ghi_f32`. */
    public static function closureGhiF32(float $dni, float $dhi, float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_ghi_f32($dni, $dhi, $zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_closure_dhi`. */
    public static function closureDhi(float $ghi, float $dni, float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dhi($ghi, $dni, $zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_closure_dhi_f32`. */
    public static function closureDhiF32(float $ghi, float $dni, float $zenith): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dhi_f32($ghi, $dni, $zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_clearsky_index`. */
    public static function clearskyIndex(float $ghi, float $clearskyGhi, float $maxIndex): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearsky_index($ghi, $clearskyGhi, $maxIndex, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_clearsky_index_f32`. */
    public static function clearskyIndexF32(float $ghi, float $clearskyGhi, float $maxIndex): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearsky_index_f32($ghi, $clearskyGhi, $maxIndex, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_tracker_ideal_rotation`. */
    public static function trackerIdealRotation(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_ideal_rotation($solarZenith, $solarAzimuth, $axisTilt, $axisAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_tracker_ideal_rotation_f32`. */
    public static function trackerIdealRotationF32(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_ideal_rotation_f32($solarZenith, $solarAzimuth, $axisTilt, $axisAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_profile_angle`. */
    public static function profileAngle(float $solarZenith, float $solarAzimuth, float $surfaceAzimuth): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_profile_angle($solarZenith, $solarAzimuth, $surfaceAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_profile_angle_f32`. */
    public static function profileAngleF32(float $solarZenith, float $solarAzimuth, float $surfaceAzimuth): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_profile_angle_f32($solarZenith, $solarAzimuth, $surfaceAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_masking_angle`. */
    public static function maskingAngle(float $surfaceTilt, float $gcr, float $slantHeight): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masking_angle($surfaceTilt, $gcr, $slantHeight, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_masking_angle_f32`. */
    public static function maskingAngleF32(float $surfaceTilt, float $gcr, float $slantHeight): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masking_angle_f32($surfaceTilt, $gcr, $slantHeight, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_row_shaded_fraction`. */
    public static function rowShadedFraction(float $profileAngle, float $surfaceTilt, float $gcr): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_row_shaded_fraction($profileAngle, $surfaceTilt, $gcr, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_row_shaded_fraction_f32`. */
    public static function rowShadedFractionF32(float $profileAngle, float $surfaceTilt, float $gcr): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_row_shaded_fraction_f32($profileAngle, $surfaceTilt, $gcr, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_masked_sky_view_factor`. */
    public static function maskedSkyViewFactor(float $surfaceTilt, float $maskingAngle): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masked_sky_view_factor($surfaceTilt, $maskingAngle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_masked_sky_view_factor_f32`. */
    public static function maskedSkyViewFactorF32(float $surfaceTilt, float $maskingAngle): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masked_sky_view_factor_f32($surfaceTilt, $maskingAngle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_tracker_rotation`. */
    public static function trackerRotation(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth, float $maxAngle, float $gcr, int $backtrack): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_rotation($solarZenith, $solarAzimuth, $axisTilt, $axisAzimuth, $maxAngle, $gcr, $backtrack, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_tracker_surface`. */
    public static function trackerSurface(float $rotation, float $axisTilt, float $axisAzimuth): SurfaceOrientation
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_surface_orientation');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_surface($rotation, $axisTilt, $axisAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return SurfaceOrientation::fromC($out);
    }

    /** Call the C function `rm_solar_tracker_rotation_f32`. */
    public static function trackerRotationF32(float $solarZenith, float $solarAzimuth, float $axisTilt, float $axisAzimuth, float $maxAngle, float $gcr, int $backtrack): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_rotation_f32($solarZenith, $solarAzimuth, $axisTilt, $axisAzimuth, $maxAngle, $gcr, $backtrack, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_tracker_surface_f32`. */
    public static function trackerSurfaceF32(float $rotation, float $axisTilt, float $axisAzimuth): SurfaceOrientation
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_surface_orientation_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_surface_f32($rotation, $axisTilt, $axisAzimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return SurfaceOrientation::fromC($out);
    }

    /** Call the C function `rm_solar_schlick_iam`. */
    public static function schlickIam(float $aoi): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_schlick_iam($aoi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_schlick_iam_f32`. */
    public static function schlickIamF32(float $aoi): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_schlick_iam_f32($aoi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_hour_angle`. */
    public static function hourAngle(float $hoursUt, float $longitude, float $equationOfTime): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hour_angle($hoursUt, $longitude, $equationOfTime, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_hour_angle_f32`. */
    public static function hourAngleF32(float $hoursUt, float $longitude, float $equationOfTime): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hour_angle_f32($hoursUt, $longitude, $equationOfTime, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_sunset_hour_angle`. */
    public static function sunsetHourAngle(float $latitude, float $declination): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sunset_hour_angle($latitude, $declination, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_sunset_hour_angle_f32`. */
    public static function sunsetHourAngleF32(float $latitude, float $declination): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sunset_hour_angle_f32($latitude, $declination, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_daily_extraterrestrial_horizontal`. */
    public static function dailyExtraterrestrialHorizontal(float $latitude, float $declination, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_daily_extraterrestrial_horizontal($latitude, $declination, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_daily_extraterrestrial_horizontal_f32`. */
    public static function dailyExtraterrestrialHorizontalF32(float $latitude, float $declination, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_daily_extraterrestrial_horizontal_f32($latitude, $declination, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_reindl_sky_diffuse`. */
    public static function reindlSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $ghi, float $dhi, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_reindl_sky_diffuse($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $ghi, $dhi, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_reindl_sky_diffuse_f32`. */
    public static function reindlSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $ghi, float $dhi, float $dniExtra): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_reindl_sky_diffuse_f32($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $ghi, $dhi, $dniExtra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_perez_sky_diffuse`. */
    public static function perezSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_perez_sky_diffuse($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $dhi, $dniExtra, $airmassAbsolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_perez_sky_diffuse_f32`. */
    public static function perezSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_perez_sky_diffuse_f32($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $dhi, $dniExtra, $airmassAbsolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_perez_components`. */
    public static function perezComponents(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): PerezParts
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_perez_parts');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_perez_components($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $dhi, $dniExtra, $airmassAbsolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return PerezParts::fromC($out);
    }

    /** Call the C function `rm_solar_perez_components_f32`. */
    public static function perezComponentsF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $dni, float $dhi, float $dniExtra, float $airmassAbsolute): PerezParts
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_perez_parts_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_perez_components_f32($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $dni, $dhi, $dniExtra, $airmassAbsolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return PerezParts::fromC($out);
    }

    /** Call the C function `rm_solar_klucher_sky_diffuse`. */
    public static function klucherSkyDiffuse(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $ghi, float $dhi): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_klucher_sky_diffuse($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $ghi, $dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_klucher_sky_diffuse_f32`. */
    public static function klucherSkyDiffuseF32(float $surfaceTilt, float $surfaceAzimuth, float $solarZenith, float $solarAzimuth, float $ghi, float $dhi): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_klucher_sky_diffuse_f32($surfaceTilt, $surfaceAzimuth, $solarZenith, $solarAzimuth, $ghi, $dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_king_sky_diffuse`. */
    public static function kingSkyDiffuse(float $surfaceTilt, float $solarZenith, float $ghi, float $dhi): float
    {
        $f = Library::ffi();
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_king_sky_diffuse($surfaceTilt, $solarZenith, $ghi, $dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_king_sky_diffuse_f32`. */
    public static function kingSkyDiffuseF32(float $surfaceTilt, float $solarZenith, float $ghi, float $dhi): float
    {
        $f = Library::ffi();
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_king_sky_diffuse_f32($surfaceTilt, $solarZenith, $ghi, $dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_sun_rise_transit_set`. */
    public static function sunRiseTransitSet(float $jd0hUt, float $deltaT, Site $site): SunTimes
    {
        $f = Library::ffi();
        $c_site = $f->new('rm_solar_site');
        $site->fillC($c_site);
        $out = $f->new('rm_solar_sun_times');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sun_rise_transit_set($jd0hUt, $deltaT, \FFI::addr($c_site), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return SunTimes::fromC($out);
    }

    /** Call the C function `rm_solar_analytic_sun_position`. */
    public static function analyticSunPosition(float $latitude, float $declination, float $hourAngle): AnalyticPosition
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_analytic_position');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_analytic_sun_position($latitude, $declination, $hourAngle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return AnalyticPosition::fromC($out);
    }

    /** Call the C function `rm_solar_sapm_iam`. */
    public static function sapmIam(float $aoi, array $b): float
    {
        $f = Library::ffi();
        $c_b = Library::array('double', $b);
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sapm_iam($aoi, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_table_iam`. */
    public static function tableIam(float $aoi, array $angles, array $values): float
    {
        $f = Library::ffi();
        $c_angles = Library::array('double', $angles);
        $c_values = Library::array('double', $values);
        $out = $f->new('double');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_table_iam($aoi, $c_angles, count($angles), $c_values, count($values), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_analytic_sun_position_f32`. */
    public static function analyticSunPositionF32(float $latitude, float $declination, float $hourAngle): AnalyticPosition
    {
        $f = Library::ffi();
        $out = $f->new('rm_solar_analytic_position_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_analytic_sun_position_f32($latitude, $declination, $hourAngle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return AnalyticPosition::fromC($out);
    }

    /** Call the C function `rm_solar_sapm_iam_f32`. */
    public static function sapmIamF32(float $aoi, array $b): float
    {
        $f = Library::ffi();
        $c_b = Library::array('float', $b);
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sapm_iam_f32($aoi, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_table_iam_f32`. */
    public static function tableIamF32(float $aoi, array $angles, array $values): float
    {
        $f = Library::ffi();
        $c_angles = Library::array('float', $angles);
        $c_values = Library::array('float', $values);
        $out = $f->new('float');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_table_iam_f32($aoi, $c_angles, count($angles), $c_values, count($values), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call the C function `rm_solar_note_text`. */
    public static function noteText(int $note): string
    {
        return \FFI::string(Library::ffi()->rm_solar_note_text($note));
    }

    /** Call the C function `rm_solar_cos_angle_of_incidence_propagate`. */
    public static function cosAngleOfIncidencePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_cos_angle_of_incidence_propagate', 4, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_relative_air_mass_propagate`. */
    public static function relativeAirMassPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_relative_air_mass_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_absolute_air_mass_propagate`. */
    public static function absoluteAirMassPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_absolute_air_mass_propagate', 2, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_extraterrestrial_irradiance_propagate`. */
    public static function extraterrestrialIrradiancePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_extraterrestrial_irradiance_propagate', 2, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_haurwitz_ghi_propagate`. */
    public static function haurwitzGhiPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_haurwitz_ghi_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_ineichen_perez_propagate`. */
    public static function ineichenPerezPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_ineichen_perez_propagate', 5, 3, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_clearness_index_propagate`. */
    public static function clearnessIndexPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_clearness_index_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_erbs_diffuse_fraction_propagate`. */
    public static function erbsDiffuseFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_erbs_diffuse_fraction_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_erbs_propagate`. */
    public static function erbsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_erbs_propagate', 3, 3, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_isotropic_sky_diffuse_propagate`. */
    public static function isotropicSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_isotropic_sky_diffuse_propagate', 2, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_ground_diffuse_propagate`. */
    public static function groundDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_ground_diffuse_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_beam_component_propagate`. */
    public static function beamComponentPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_beam_component_propagate', 5, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_hay_davies_sky_diffuse_propagate`. */
    public static function hayDaviesSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_hay_davies_sky_diffuse_propagate', 7, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_ashrae_iam_propagate`. */
    public static function ashraeIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_ashrae_iam_propagate', 2, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_martin_ruiz_iam_propagate`. */
    public static function martinRuizIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_martin_ruiz_iam_propagate', 2, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_physical_iam_propagate`. */
    public static function physicalIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_physical_iam_propagate', 4, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_sandia_module_temperature_propagate`. */
    public static function sandiaModuleTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_sandia_module_temperature_propagate', 5, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_sandia_cell_temperature_propagate`. */
    public static function sandiaCellTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_sandia_cell_temperature_propagate', 6, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_faiman_temperature_propagate`. */
    public static function faimanTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_faiman_temperature_propagate', 5, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_pvsyst_temperature_propagate`. */
    public static function pvsystTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_pvsyst_temperature_propagate', 7, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_delta_t_propagate`. */
    public static function deltaTPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_delta_t_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_ross_temperature_propagate`. */
    public static function rossTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_ross_temperature_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_noct_simple_temperature_propagate`. */
    public static function noctSimpleTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_noct_simple_temperature_propagate', 5, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_generic_linear_temperature_propagate`. */
    public static function genericLinearTemperaturePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_generic_linear_temperature_propagate', 7, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_boland_diffuse_fraction_propagate`. */
    public static function bolandDiffuseFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_boland_diffuse_fraction_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_boland_propagate`. */
    public static function bolandPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_boland_propagate', 5, 3, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_orgill_hollands_diffuse_fraction_propagate`. */
    public static function orgillHollandsDiffuseFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_orgill_hollands_diffuse_fraction_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_orgill_hollands_propagate`. */
    public static function orgillHollandsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_orgill_hollands_propagate', 3, 3, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_closure_dni_propagate`. */
    public static function closureDniPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_closure_dni_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_closure_ghi_propagate`. */
    public static function closureGhiPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_closure_ghi_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_closure_dhi_propagate`. */
    public static function closureDhiPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_closure_dhi_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_clearsky_index_propagate`. */
    public static function clearskyIndexPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_clearsky_index_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_tracker_ideal_rotation_propagate`. */
    public static function trackerIdealRotationPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_tracker_ideal_rotation_propagate', 4, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_profile_angle_propagate`. */
    public static function profileAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_profile_angle_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_masking_angle_propagate`. */
    public static function maskingAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_masking_angle_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_row_shaded_fraction_propagate`. */
    public static function rowShadedFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_row_shaded_fraction_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_masked_sky_view_factor_propagate`. */
    public static function maskedSkyViewFactorPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_masked_sky_view_factor_propagate', 2, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_schlick_iam_propagate`. */
    public static function schlickIamPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_schlick_iam_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_hour_angle_propagate`. */
    public static function hourAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_hour_angle_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_sunset_hour_angle_propagate`. */
    public static function sunsetHourAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_sunset_hour_angle_propagate', 2, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_daily_extraterrestrial_horizontal_propagate`. */
    public static function dailyExtraterrestrialHorizontalPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_daily_extraterrestrial_horizontal_propagate', 3, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_reindl_sky_diffuse_propagate`. */
    public static function reindlSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_reindl_sky_diffuse_propagate', 8, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_perez_sky_diffuse_propagate`. */
    public static function perezSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_perez_sky_diffuse_propagate', 8, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_klucher_sky_diffuse_propagate`. */
    public static function klucherSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_klucher_sky_diffuse_propagate', 6, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_king_sky_diffuse_propagate`. */
    public static function kingSkyDiffusePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_king_sky_diffuse_propagate', 4, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_unix_to_julian_day_propagate`. */
    public static function unixToJulianDayPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_unix_to_julian_day_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_spa_geocentric_propagate`. */
    public static function spaGeocentricPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_spa_geocentric_propagate', 2, 11, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_solar_position_propagate`. */
    public static function solarPositionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_solar_position_propagate', 2, 7, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_spa_topocentric_propagate`. */
    public static function spaTopocentricPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_spa_topocentric_propagate', 0, 7, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_sun_rise_transit_set_propagate`. */
    public static function sunRiseTransitSetPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_sun_rise_transit_set_propagate', 2, 3, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_analytic_sun_position_propagate`. */
    public static function analyticSunPositionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_analytic_sun_position_propagate', 3, 2, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_tracker_rotation_propagate`. */
    public static function trackerRotationPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false, int $backtrack): PropagateResult
    {
        return Propagate::call('rm_solar_tracker_rotation_propagate', 6, 1, $values, $stdDevs, $corr, $gradient, [$backtrack]);
    }

    /** Call the C function `rm_solar_tracker_surface_propagate`. */
    public static function trackerSurfacePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_tracker_surface_propagate', 3, 2, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_airmass_kasten1966_propagate`. */
    public static function airmassKasten1966Propagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_airmass_kasten1966_propagate', 1, 1, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_perez_components_propagate`. */
    public static function perezComponentsPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): PropagateResult
    {
        return Propagate::call('rm_solar_perez_components_propagate', 8, 3, $values, $stdDevs, $corr, $gradient, []);
    }

    /** Call the C function `rm_solar_cos_angle_of_incidence_u`. */
    public static function cosAngleOfIncidenceMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_cos_angle_of_incidence_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_cos_angle_of_incidence_f32_u`. */
    public static function cosAngleOfIncidenceF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured_f32');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_cos_angle_of_incidence_f32_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_relative_air_mass_u`. */
    public static function relativeAirMassMeasured(Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_relative_air_mass_u($c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_relative_air_mass_f32_u`. */
    public static function relativeAirMassF32Measured(Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_relative_air_mass_f32_u($c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_absolute_air_mass_u`. */
    public static function absoluteAirMassMeasured(Measured $relativeAirMass, Measured $pressure): MeasuredOut
    {
        $f = Library::ffi();
        $c_relative_air_mass = $f->new('rm_measured');
        $relativeAirMass->fillC($c_relative_air_mass);
        $c_pressure = $f->new('rm_measured');
        $pressure->fillC($c_pressure);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_absolute_air_mass_u($c_relative_air_mass, $c_pressure, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_absolute_air_mass_f32_u`. */
    public static function absoluteAirMassF32Measured(Measured $relativeAirMass, Measured $pressure): MeasuredOut
    {
        $f = Library::ffi();
        $c_relative_air_mass = $f->new('rm_measured_f32');
        $relativeAirMass->fillC($c_relative_air_mass);
        $c_pressure = $f->new('rm_measured_f32');
        $pressure->fillC($c_pressure);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_absolute_air_mass_f32_u($c_relative_air_mass, $c_pressure, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_extraterrestrial_irradiance_u`. */
    public static function extraterrestrialIrradianceMeasured(Measured $dayOfYear, Measured $solarConstant): MeasuredOut
    {
        $f = Library::ffi();
        $c_day_of_year = $f->new('rm_measured');
        $dayOfYear->fillC($c_day_of_year);
        $c_solar_constant = $f->new('rm_measured');
        $solarConstant->fillC($c_solar_constant);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_extraterrestrial_irradiance_u($c_day_of_year, $c_solar_constant, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_extraterrestrial_irradiance_f32_u`. */
    public static function extraterrestrialIrradianceF32Measured(Measured $dayOfYear, Measured $solarConstant): MeasuredOut
    {
        $f = Library::ffi();
        $c_day_of_year = $f->new('rm_measured_f32');
        $dayOfYear->fillC($c_day_of_year);
        $c_solar_constant = $f->new('rm_measured_f32');
        $solarConstant->fillC($c_solar_constant);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_extraterrestrial_irradiance_f32_u($c_day_of_year, $c_solar_constant, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_haurwitz_ghi_u`. */
    public static function haurwitzGhiMeasured(Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_haurwitz_ghi_u($c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_haurwitz_ghi_f32_u`. */
    public static function haurwitzGhiF32Measured(Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_haurwitz_ghi_f32_u($c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ineichen_perez_u`. */
    public static function ineichenPerezMeasured(Measured $zenith, Measured $airMass, Measured $linkeTurbidity, Measured $altitude, Measured $dniExtra): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $c_air_mass = $f->new('rm_measured');
        $airMass->fillC($c_air_mass);
        $c_linke_turbidity = $f->new('rm_measured');
        $linkeTurbidity->fillC($c_linke_turbidity);
        $c_altitude = $f->new('rm_measured');
        $altitude->fillC($c_altitude);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_solar_components_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ineichen_perez_u($c_zenith, $c_air_mass, $c_linke_turbidity, $c_altitude, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ineichen_perez_f32_u`. */
    public static function ineichenPerezF32Measured(Measured $zenith, Measured $airMass, Measured $linkeTurbidity, Measured $altitude, Measured $dniExtra): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $c_air_mass = $f->new('rm_measured_f32');
        $airMass->fillC($c_air_mass);
        $c_linke_turbidity = $f->new('rm_measured_f32');
        $linkeTurbidity->fillC($c_linke_turbidity);
        $c_altitude = $f->new('rm_measured_f32');
        $altitude->fillC($c_altitude);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_solar_components_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ineichen_perez_f32_u($c_zenith, $c_air_mass, $c_linke_turbidity, $c_altitude, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_clearness_index_u`. */
    public static function clearnessIndexMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearness_index_u($c_ghi, $c_zenith, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_clearness_index_f32_u`. */
    public static function clearnessIndexF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearness_index_f32_u($c_ghi, $c_zenith, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_erbs_diffuse_fraction_u`. */
    public static function erbsDiffuseFractionMeasured(Measured $clearnessIndex): MeasuredOut
    {
        $f = Library::ffi();
        $c_clearness_index = $f->new('rm_measured');
        $clearnessIndex->fillC($c_clearness_index);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs_diffuse_fraction_u($c_clearness_index, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_erbs_diffuse_fraction_f32_u`. */
    public static function erbsDiffuseFractionF32Measured(Measured $clearnessIndex): MeasuredOut
    {
        $f = Library::ffi();
        $c_clearness_index = $f->new('rm_measured_f32');
        $clearnessIndex->fillC($c_clearness_index);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs_diffuse_fraction_f32_u($c_clearness_index, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_erbs_u`. */
    public static function erbsMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_solar_components_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs_u($c_ghi, $c_zenith, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_erbs_f32_u`. */
    public static function erbsF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_solar_components_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_erbs_f32_u($c_ghi, $c_zenith, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_isotropic_sky_diffuse_u`. */
    public static function isotropicSkyDiffuseMeasured(Measured $surfaceTilt, Measured $dhi): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_isotropic_sky_diffuse_u($c_surface_tilt, $c_dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_isotropic_sky_diffuse_f32_u`. */
    public static function isotropicSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $dhi): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_isotropic_sky_diffuse_f32_u($c_surface_tilt, $c_dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ground_diffuse_u`. */
    public static function groundDiffuseMeasured(Measured $surfaceTilt, Measured $ghi, Measured $albedo): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_albedo = $f->new('rm_measured');
        $albedo->fillC($c_albedo);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ground_diffuse_u($c_surface_tilt, $c_ghi, $c_albedo, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ground_diffuse_f32_u`. */
    public static function groundDiffuseF32Measured(Measured $surfaceTilt, Measured $ghi, Measured $albedo): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_albedo = $f->new('rm_measured_f32');
        $albedo->fillC($c_albedo);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ground_diffuse_f32_u($c_surface_tilt, $c_ghi, $c_albedo, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_beam_component_u`. */
    public static function beamComponentMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured');
        $dni->fillC($c_dni);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_beam_component_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_beam_component_f32_u`. */
    public static function beamComponentF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured_f32');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured_f32');
        $dni->fillC($c_dni);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_beam_component_f32_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_hay_davies_sky_diffuse_u`. */
    public static function hayDaviesSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured');
        $dni->fillC($c_dni);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hay_davies_sky_diffuse_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, $c_dhi, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_hay_davies_sky_diffuse_f32_u`. */
    public static function hayDaviesSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured_f32');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured_f32');
        $dni->fillC($c_dni);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hay_davies_sky_diffuse_f32_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, $c_dhi, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ashrae_iam_u`. */
    public static function ashraeIamMeasured(Measured $aoi, Measured $b0): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured');
        $aoi->fillC($c_aoi);
        $c_b0 = $f->new('rm_measured');
        $b0->fillC($c_b0);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ashrae_iam_u($c_aoi, $c_b0, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ashrae_iam_f32_u`. */
    public static function ashraeIamF32Measured(Measured $aoi, Measured $b0): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured_f32');
        $aoi->fillC($c_aoi);
        $c_b0 = $f->new('rm_measured_f32');
        $b0->fillC($c_b0);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ashrae_iam_f32_u($c_aoi, $c_b0, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_martin_ruiz_iam_u`. */
    public static function martinRuizIamMeasured(Measured $aoi, Measured $aR): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured');
        $aoi->fillC($c_aoi);
        $c_a_r = $f->new('rm_measured');
        $aR->fillC($c_a_r);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_martin_ruiz_iam_u($c_aoi, $c_a_r, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_martin_ruiz_iam_f32_u`. */
    public static function martinRuizIamF32Measured(Measured $aoi, Measured $aR): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured_f32');
        $aoi->fillC($c_aoi);
        $c_a_r = $f->new('rm_measured_f32');
        $aR->fillC($c_a_r);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_martin_ruiz_iam_f32_u($c_aoi, $c_a_r, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_physical_iam_u`. */
    public static function physicalIamMeasured(Measured $aoi, Measured $n, Measured $extinction, Measured $thickness): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured');
        $aoi->fillC($c_aoi);
        $c_n = $f->new('rm_measured');
        $n->fillC($c_n);
        $c_extinction = $f->new('rm_measured');
        $extinction->fillC($c_extinction);
        $c_thickness = $f->new('rm_measured');
        $thickness->fillC($c_thickness);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_physical_iam_u($c_aoi, $c_n, $c_extinction, $c_thickness, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_physical_iam_f32_u`. */
    public static function physicalIamF32Measured(Measured $aoi, Measured $n, Measured $extinction, Measured $thickness): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured_f32');
        $aoi->fillC($c_aoi);
        $c_n = $f->new('rm_measured_f32');
        $n->fillC($c_n);
        $c_extinction = $f->new('rm_measured_f32');
        $extinction->fillC($c_extinction);
        $c_thickness = $f->new('rm_measured_f32');
        $thickness->fillC($c_thickness);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_physical_iam_f32_u($c_aoi, $c_n, $c_extinction, $c_thickness, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_sandia_module_temperature_u`. */
    public static function sandiaModuleTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured');
        $windSpeed->fillC($c_wind_speed);
        $c_a = $f->new('rm_measured');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured');
        $b->fillC($c_b);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_module_temperature_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_a, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_sandia_module_temperature_f32_u`. */
    public static function sandiaModuleTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured_f32');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured_f32');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured_f32');
        $windSpeed->fillC($c_wind_speed);
        $c_a = $f->new('rm_measured_f32');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured_f32');
        $b->fillC($c_b);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_module_temperature_f32_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_a, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_sandia_cell_temperature_u`. */
    public static function sandiaCellTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b, Measured $deltaT): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured');
        $windSpeed->fillC($c_wind_speed);
        $c_a = $f->new('rm_measured');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured');
        $b->fillC($c_b);
        $c_delta_t = $f->new('rm_measured');
        $deltaT->fillC($c_delta_t);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_cell_temperature_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_a, $c_b, $c_delta_t, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_sandia_cell_temperature_f32_u`. */
    public static function sandiaCellTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $a, Measured $b, Measured $deltaT): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured_f32');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured_f32');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured_f32');
        $windSpeed->fillC($c_wind_speed);
        $c_a = $f->new('rm_measured_f32');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured_f32');
        $b->fillC($c_b);
        $c_delta_t = $f->new('rm_measured_f32');
        $deltaT->fillC($c_delta_t);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sandia_cell_temperature_f32_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_a, $c_b, $c_delta_t, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_faiman_temperature_u`. */
    public static function faimanTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $u0, Measured $u1): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured');
        $windSpeed->fillC($c_wind_speed);
        $c_u0 = $f->new('rm_measured');
        $u0->fillC($c_u0);
        $c_u1 = $f->new('rm_measured');
        $u1->fillC($c_u1);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_faiman_temperature_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_u0, $c_u1, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_faiman_temperature_f32_u`. */
    public static function faimanTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $u0, Measured $u1): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured_f32');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured_f32');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured_f32');
        $windSpeed->fillC($c_wind_speed);
        $c_u0 = $f->new('rm_measured_f32');
        $u0->fillC($c_u0);
        $c_u1 = $f->new('rm_measured_f32');
        $u1->fillC($c_u1);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_faiman_temperature_f32_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_u0, $c_u1, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_pvsyst_temperature_u`. */
    public static function pvsystTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uC, Measured $uV, Measured $moduleEfficiency, Measured $alphaAbsorption): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured');
        $windSpeed->fillC($c_wind_speed);
        $c_u_c = $f->new('rm_measured');
        $uC->fillC($c_u_c);
        $c_u_v = $f->new('rm_measured');
        $uV->fillC($c_u_v);
        $c_module_efficiency = $f->new('rm_measured');
        $moduleEfficiency->fillC($c_module_efficiency);
        $c_alpha_absorption = $f->new('rm_measured');
        $alphaAbsorption->fillC($c_alpha_absorption);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_pvsyst_temperature_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_u_c, $c_u_v, $c_module_efficiency, $c_alpha_absorption, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_pvsyst_temperature_f32_u`. */
    public static function pvsystTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uC, Measured $uV, Measured $moduleEfficiency, Measured $alphaAbsorption): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured_f32');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured_f32');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured_f32');
        $windSpeed->fillC($c_wind_speed);
        $c_u_c = $f->new('rm_measured_f32');
        $uC->fillC($c_u_c);
        $c_u_v = $f->new('rm_measured_f32');
        $uV->fillC($c_u_v);
        $c_module_efficiency = $f->new('rm_measured_f32');
        $moduleEfficiency->fillC($c_module_efficiency);
        $c_alpha_absorption = $f->new('rm_measured_f32');
        $alphaAbsorption->fillC($c_alpha_absorption);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_pvsyst_temperature_f32_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_u_c, $c_u_v, $c_module_efficiency, $c_alpha_absorption, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_delta_t_u`. */
    public static function deltaTMeasured(Measured $year): MeasuredOut
    {
        $f = Library::ffi();
        $c_year = $f->new('rm_measured');
        $year->fillC($c_year);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_delta_t_u($c_year, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_delta_t_f32_u`. */
    public static function deltaTF32Measured(Measured $year): MeasuredOut
    {
        $f = Library::ffi();
        $c_year = $f->new('rm_measured_f32');
        $year->fillC($c_year);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_delta_t_f32_u($c_year, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ross_temperature_u`. */
    public static function rossTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $noct): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured');
        $tempAir->fillC($c_temp_air);
        $c_noct = $f->new('rm_measured');
        $noct->fillC($c_noct);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ross_temperature_u($c_poa_global, $c_temp_air, $c_noct, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_ross_temperature_f32_u`. */
    public static function rossTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $noct): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured_f32');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured_f32');
        $tempAir->fillC($c_temp_air);
        $c_noct = $f->new('rm_measured_f32');
        $noct->fillC($c_noct);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_ross_temperature_f32_u($c_poa_global, $c_temp_air, $c_noct, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_noct_simple_temperature_u`. */
    public static function noctSimpleTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $noct, Measured $moduleEfficiency, Measured $transmittanceAbsorptance): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured');
        $tempAir->fillC($c_temp_air);
        $c_noct = $f->new('rm_measured');
        $noct->fillC($c_noct);
        $c_module_efficiency = $f->new('rm_measured');
        $moduleEfficiency->fillC($c_module_efficiency);
        $c_transmittance_absorptance = $f->new('rm_measured');
        $transmittanceAbsorptance->fillC($c_transmittance_absorptance);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_noct_simple_temperature_u($c_poa_global, $c_temp_air, $c_noct, $c_module_efficiency, $c_transmittance_absorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_noct_simple_temperature_f32_u`. */
    public static function noctSimpleTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $noct, Measured $moduleEfficiency, Measured $transmittanceAbsorptance): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured_f32');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured_f32');
        $tempAir->fillC($c_temp_air);
        $c_noct = $f->new('rm_measured_f32');
        $noct->fillC($c_noct);
        $c_module_efficiency = $f->new('rm_measured_f32');
        $moduleEfficiency->fillC($c_module_efficiency);
        $c_transmittance_absorptance = $f->new('rm_measured_f32');
        $transmittanceAbsorptance->fillC($c_transmittance_absorptance);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_noct_simple_temperature_f32_u($c_poa_global, $c_temp_air, $c_noct, $c_module_efficiency, $c_transmittance_absorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_generic_linear_temperature_u`. */
    public static function genericLinearTemperatureMeasured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uConst, Measured $duWind, Measured $moduleEfficiency, Measured $absorptance): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured');
        $windSpeed->fillC($c_wind_speed);
        $c_u_const = $f->new('rm_measured');
        $uConst->fillC($c_u_const);
        $c_du_wind = $f->new('rm_measured');
        $duWind->fillC($c_du_wind);
        $c_module_efficiency = $f->new('rm_measured');
        $moduleEfficiency->fillC($c_module_efficiency);
        $c_absorptance = $f->new('rm_measured');
        $absorptance->fillC($c_absorptance);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_generic_linear_temperature_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_u_const, $c_du_wind, $c_module_efficiency, $c_absorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_generic_linear_temperature_f32_u`. */
    public static function genericLinearTemperatureF32Measured(Measured $poaGlobal, Measured $tempAir, Measured $windSpeed, Measured $uConst, Measured $duWind, Measured $moduleEfficiency, Measured $absorptance): MeasuredOut
    {
        $f = Library::ffi();
        $c_poa_global = $f->new('rm_measured_f32');
        $poaGlobal->fillC($c_poa_global);
        $c_temp_air = $f->new('rm_measured_f32');
        $tempAir->fillC($c_temp_air);
        $c_wind_speed = $f->new('rm_measured_f32');
        $windSpeed->fillC($c_wind_speed);
        $c_u_const = $f->new('rm_measured_f32');
        $uConst->fillC($c_u_const);
        $c_du_wind = $f->new('rm_measured_f32');
        $duWind->fillC($c_du_wind);
        $c_module_efficiency = $f->new('rm_measured_f32');
        $moduleEfficiency->fillC($c_module_efficiency);
        $c_absorptance = $f->new('rm_measured_f32');
        $absorptance->fillC($c_absorptance);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_generic_linear_temperature_f32_u($c_poa_global, $c_temp_air, $c_wind_speed, $c_u_const, $c_du_wind, $c_module_efficiency, $c_absorptance, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_boland_diffuse_fraction_u`. */
    public static function bolandDiffuseFractionMeasured(Measured $clearnessIndex, Measured $a, Measured $b): MeasuredOut
    {
        $f = Library::ffi();
        $c_clearness_index = $f->new('rm_measured');
        $clearnessIndex->fillC($c_clearness_index);
        $c_a = $f->new('rm_measured');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured');
        $b->fillC($c_b);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland_diffuse_fraction_u($c_clearness_index, $c_a, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_boland_diffuse_fraction_f32_u`. */
    public static function bolandDiffuseFractionF32Measured(Measured $clearnessIndex, Measured $a, Measured $b): MeasuredOut
    {
        $f = Library::ffi();
        $c_clearness_index = $f->new('rm_measured_f32');
        $clearnessIndex->fillC($c_clearness_index);
        $c_a = $f->new('rm_measured_f32');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured_f32');
        $b->fillC($c_b);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland_diffuse_fraction_f32_u($c_clearness_index, $c_a, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_boland_u`. */
    public static function bolandMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra, Measured $a, Measured $b): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $c_a = $f->new('rm_measured');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured');
        $b->fillC($c_b);
        $out = $f->new('rm_solar_components_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland_u($c_ghi, $c_zenith, $c_dni_extra, $c_a, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_boland_f32_u`. */
    public static function bolandF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra, Measured $a, Measured $b): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $c_a = $f->new('rm_measured_f32');
        $a->fillC($c_a);
        $c_b = $f->new('rm_measured_f32');
        $b->fillC($c_b);
        $out = $f->new('rm_solar_components_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_boland_f32_u($c_ghi, $c_zenith, $c_dni_extra, $c_a, $c_b, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_orgill_hollands_diffuse_fraction_u`. */
    public static function orgillHollandsDiffuseFractionMeasured(Measured $clearnessIndex): MeasuredOut
    {
        $f = Library::ffi();
        $c_clearness_index = $f->new('rm_measured');
        $clearnessIndex->fillC($c_clearness_index);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands_diffuse_fraction_u($c_clearness_index, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_orgill_hollands_diffuse_fraction_f32_u`. */
    public static function orgillHollandsDiffuseFractionF32Measured(Measured $clearnessIndex): MeasuredOut
    {
        $f = Library::ffi();
        $c_clearness_index = $f->new('rm_measured_f32');
        $clearnessIndex->fillC($c_clearness_index);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands_diffuse_fraction_f32_u($c_clearness_index, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_orgill_hollands_u`. */
    public static function orgillHollandsMeasured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_solar_components_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands_u($c_ghi, $c_zenith, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_orgill_hollands_f32_u`. */
    public static function orgillHollandsF32Measured(Measured $ghi, Measured $zenith, Measured $dniExtra): ComponentsMeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_solar_components_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_orgill_hollands_f32_u($c_ghi, $c_zenith, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return ComponentsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_closure_dni_u`. */
    public static function closureDniMeasured(Measured $ghi, Measured $dhi, Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dni_u($c_ghi, $c_dhi, $c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_closure_dni_f32_u`. */
    public static function closureDniF32Measured(Measured $ghi, Measured $dhi, Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dni_f32_u($c_ghi, $c_dhi, $c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_closure_ghi_u`. */
    public static function closureGhiMeasured(Measured $dni, Measured $dhi, Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_dni = $f->new('rm_measured');
        $dni->fillC($c_dni);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_ghi_u($c_dni, $c_dhi, $c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_closure_ghi_f32_u`. */
    public static function closureGhiF32Measured(Measured $dni, Measured $dhi, Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_dni = $f->new('rm_measured_f32');
        $dni->fillC($c_dni);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_ghi_f32_u($c_dni, $c_dhi, $c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_closure_dhi_u`. */
    public static function closureDhiMeasured(Measured $ghi, Measured $dni, Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_dni = $f->new('rm_measured');
        $dni->fillC($c_dni);
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dhi_u($c_ghi, $c_dni, $c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_closure_dhi_f32_u`. */
    public static function closureDhiF32Measured(Measured $ghi, Measured $dni, Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_dni = $f->new('rm_measured_f32');
        $dni->fillC($c_dni);
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_closure_dhi_f32_u($c_ghi, $c_dni, $c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_clearsky_index_u`. */
    public static function clearskyIndexMeasured(Measured $ghi, Measured $clearskyGhi, Measured $maxIndex): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_clearsky_ghi = $f->new('rm_measured');
        $clearskyGhi->fillC($c_clearsky_ghi);
        $c_max_index = $f->new('rm_measured');
        $maxIndex->fillC($c_max_index);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearsky_index_u($c_ghi, $c_clearsky_ghi, $c_max_index, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_clearsky_index_f32_u`. */
    public static function clearskyIndexF32Measured(Measured $ghi, Measured $clearskyGhi, Measured $maxIndex): MeasuredOut
    {
        $f = Library::ffi();
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_clearsky_ghi = $f->new('rm_measured_f32');
        $clearskyGhi->fillC($c_clearsky_ghi);
        $c_max_index = $f->new('rm_measured_f32');
        $maxIndex->fillC($c_max_index);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_clearsky_index_f32_u($c_ghi, $c_clearsky_ghi, $c_max_index, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_tracker_ideal_rotation_u`. */
    public static function trackerIdealRotationMeasured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth): MeasuredOut
    {
        $f = Library::ffi();
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_axis_tilt = $f->new('rm_measured');
        $axisTilt->fillC($c_axis_tilt);
        $c_axis_azimuth = $f->new('rm_measured');
        $axisAzimuth->fillC($c_axis_azimuth);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_ideal_rotation_u($c_solar_zenith, $c_solar_azimuth, $c_axis_tilt, $c_axis_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_tracker_ideal_rotation_f32_u`. */
    public static function trackerIdealRotationF32Measured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth): MeasuredOut
    {
        $f = Library::ffi();
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_axis_tilt = $f->new('rm_measured_f32');
        $axisTilt->fillC($c_axis_tilt);
        $c_axis_azimuth = $f->new('rm_measured_f32');
        $axisAzimuth->fillC($c_axis_azimuth);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_ideal_rotation_f32_u($c_solar_zenith, $c_solar_azimuth, $c_axis_tilt, $c_axis_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_profile_angle_u`. */
    public static function profileAngleMeasured(Measured $solarZenith, Measured $solarAzimuth, Measured $surfaceAzimuth): MeasuredOut
    {
        $f = Library::ffi();
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_profile_angle_u($c_solar_zenith, $c_solar_azimuth, $c_surface_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_profile_angle_f32_u`. */
    public static function profileAngleF32Measured(Measured $solarZenith, Measured $solarAzimuth, Measured $surfaceAzimuth): MeasuredOut
    {
        $f = Library::ffi();
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_surface_azimuth = $f->new('rm_measured_f32');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_profile_angle_f32_u($c_solar_zenith, $c_solar_azimuth, $c_surface_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_masking_angle_u`. */
    public static function maskingAngleMeasured(Measured $surfaceTilt, Measured $gcr, Measured $slantHeight): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_gcr = $f->new('rm_measured');
        $gcr->fillC($c_gcr);
        $c_slant_height = $f->new('rm_measured');
        $slantHeight->fillC($c_slant_height);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masking_angle_u($c_surface_tilt, $c_gcr, $c_slant_height, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_masking_angle_f32_u`. */
    public static function maskingAngleF32Measured(Measured $surfaceTilt, Measured $gcr, Measured $slantHeight): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_gcr = $f->new('rm_measured_f32');
        $gcr->fillC($c_gcr);
        $c_slant_height = $f->new('rm_measured_f32');
        $slantHeight->fillC($c_slant_height);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masking_angle_f32_u($c_surface_tilt, $c_gcr, $c_slant_height, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_row_shaded_fraction_u`. */
    public static function rowShadedFractionMeasured(Measured $profileAngle, Measured $surfaceTilt, Measured $gcr): MeasuredOut
    {
        $f = Library::ffi();
        $c_profile_angle = $f->new('rm_measured');
        $profileAngle->fillC($c_profile_angle);
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_gcr = $f->new('rm_measured');
        $gcr->fillC($c_gcr);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_row_shaded_fraction_u($c_profile_angle, $c_surface_tilt, $c_gcr, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_row_shaded_fraction_f32_u`. */
    public static function rowShadedFractionF32Measured(Measured $profileAngle, Measured $surfaceTilt, Measured $gcr): MeasuredOut
    {
        $f = Library::ffi();
        $c_profile_angle = $f->new('rm_measured_f32');
        $profileAngle->fillC($c_profile_angle);
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_gcr = $f->new('rm_measured_f32');
        $gcr->fillC($c_gcr);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_row_shaded_fraction_f32_u($c_profile_angle, $c_surface_tilt, $c_gcr, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_masked_sky_view_factor_u`. */
    public static function maskedSkyViewFactorMeasured(Measured $surfaceTilt, Measured $maskingAngle): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_masking_angle = $f->new('rm_measured');
        $maskingAngle->fillC($c_masking_angle);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masked_sky_view_factor_u($c_surface_tilt, $c_masking_angle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_masked_sky_view_factor_f32_u`. */
    public static function maskedSkyViewFactorF32Measured(Measured $surfaceTilt, Measured $maskingAngle): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_masking_angle = $f->new('rm_measured_f32');
        $maskingAngle->fillC($c_masking_angle);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_masked_sky_view_factor_f32_u($c_surface_tilt, $c_masking_angle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_schlick_iam_u`. */
    public static function schlickIamMeasured(Measured $aoi): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured');
        $aoi->fillC($c_aoi);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_schlick_iam_u($c_aoi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_schlick_iam_f32_u`. */
    public static function schlickIamF32Measured(Measured $aoi): MeasuredOut
    {
        $f = Library::ffi();
        $c_aoi = $f->new('rm_measured_f32');
        $aoi->fillC($c_aoi);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_schlick_iam_f32_u($c_aoi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_hour_angle_u`. */
    public static function hourAngleMeasured(Measured $hoursUt, Measured $longitude, Measured $equationOfTime): MeasuredOut
    {
        $f = Library::ffi();
        $c_hours_ut = $f->new('rm_measured');
        $hoursUt->fillC($c_hours_ut);
        $c_longitude = $f->new('rm_measured');
        $longitude->fillC($c_longitude);
        $c_equation_of_time = $f->new('rm_measured');
        $equationOfTime->fillC($c_equation_of_time);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hour_angle_u($c_hours_ut, $c_longitude, $c_equation_of_time, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_hour_angle_f32_u`. */
    public static function hourAngleF32Measured(Measured $hoursUt, Measured $longitude, Measured $equationOfTime): MeasuredOut
    {
        $f = Library::ffi();
        $c_hours_ut = $f->new('rm_measured_f32');
        $hoursUt->fillC($c_hours_ut);
        $c_longitude = $f->new('rm_measured_f32');
        $longitude->fillC($c_longitude);
        $c_equation_of_time = $f->new('rm_measured_f32');
        $equationOfTime->fillC($c_equation_of_time);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_hour_angle_f32_u($c_hours_ut, $c_longitude, $c_equation_of_time, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_sunset_hour_angle_u`. */
    public static function sunsetHourAngleMeasured(Measured $latitude, Measured $declination): MeasuredOut
    {
        $f = Library::ffi();
        $c_latitude = $f->new('rm_measured');
        $latitude->fillC($c_latitude);
        $c_declination = $f->new('rm_measured');
        $declination->fillC($c_declination);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sunset_hour_angle_u($c_latitude, $c_declination, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_sunset_hour_angle_f32_u`. */
    public static function sunsetHourAngleF32Measured(Measured $latitude, Measured $declination): MeasuredOut
    {
        $f = Library::ffi();
        $c_latitude = $f->new('rm_measured_f32');
        $latitude->fillC($c_latitude);
        $c_declination = $f->new('rm_measured_f32');
        $declination->fillC($c_declination);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sunset_hour_angle_f32_u($c_latitude, $c_declination, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_daily_extraterrestrial_horizontal_u`. */
    public static function dailyExtraterrestrialHorizontalMeasured(Measured $latitude, Measured $declination, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_latitude = $f->new('rm_measured');
        $latitude->fillC($c_latitude);
        $c_declination = $f->new('rm_measured');
        $declination->fillC($c_declination);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_daily_extraterrestrial_horizontal_u($c_latitude, $c_declination, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_daily_extraterrestrial_horizontal_f32_u`. */
    public static function dailyExtraterrestrialHorizontalF32Measured(Measured $latitude, Measured $declination, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_latitude = $f->new('rm_measured_f32');
        $latitude->fillC($c_latitude);
        $c_declination = $f->new('rm_measured_f32');
        $declination->fillC($c_declination);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_daily_extraterrestrial_horizontal_f32_u($c_latitude, $c_declination, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_reindl_sky_diffuse_u`. */
    public static function reindlSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $ghi, Measured $dhi, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured');
        $dni->fillC($c_dni);
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_reindl_sky_diffuse_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, $c_ghi, $c_dhi, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_reindl_sky_diffuse_f32_u`. */
    public static function reindlSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $ghi, Measured $dhi, Measured $dniExtra): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured_f32');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured_f32');
        $dni->fillC($c_dni);
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_reindl_sky_diffuse_f32_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, $c_ghi, $c_dhi, $c_dni_extra, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_perez_sky_diffuse_u`. */
    public static function perezSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra, Measured $airmassAbsolute): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured');
        $dni->fillC($c_dni);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $c_airmass_absolute = $f->new('rm_measured');
        $airmassAbsolute->fillC($c_airmass_absolute);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_perez_sky_diffuse_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, $c_dhi, $c_dni_extra, $c_airmass_absolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_perez_sky_diffuse_f32_u`. */
    public static function perezSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra, Measured $airmassAbsolute): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured_f32');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured_f32');
        $dni->fillC($c_dni);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $c_dni_extra = $f->new('rm_measured_f32');
        $dniExtra->fillC($c_dni_extra);
        $c_airmass_absolute = $f->new('rm_measured_f32');
        $airmassAbsolute->fillC($c_airmass_absolute);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_perez_sky_diffuse_f32_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, $c_dhi, $c_dni_extra, $c_airmass_absolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_klucher_sky_diffuse_u`. */
    public static function klucherSkyDiffuseMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $ghi, Measured $dhi): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_klucher_sky_diffuse_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_ghi, $c_dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_klucher_sky_diffuse_f32_u`. */
    public static function klucherSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $ghi, Measured $dhi): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured_f32');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_klucher_sky_diffuse_f32_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_ghi, $c_dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_king_sky_diffuse_u`. */
    public static function kingSkyDiffuseMeasured(Measured $surfaceTilt, Measured $solarZenith, Measured $ghi, Measured $dhi): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_ghi = $f->new('rm_measured');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_king_sky_diffuse_u($c_surface_tilt, $c_solar_zenith, $c_ghi, $c_dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_king_sky_diffuse_f32_u`. */
    public static function kingSkyDiffuseF32Measured(Measured $surfaceTilt, Measured $solarZenith, Measured $ghi, Measured $dhi): MeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured_f32');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_ghi = $f->new('rm_measured_f32');
        $ghi->fillC($c_ghi);
        $c_dhi = $f->new('rm_measured_f32');
        $dhi->fillC($c_dhi);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_king_sky_diffuse_f32_u($c_surface_tilt, $c_solar_zenith, $c_ghi, $c_dhi, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_unix_to_julian_day_u`. */
    public static function unixToJulianDayMeasured(Measured $seconds): MeasuredOut
    {
        $f = Library::ffi();
        $c_seconds = $f->new('rm_measured');
        $seconds->fillC($c_seconds);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_unix_to_julian_day_u($c_seconds, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_tracker_rotation_u`. */
    public static function trackerRotationMeasured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth, Measured $maxAngle, Measured $gcr, int $backtrack): MeasuredOut
    {
        $f = Library::ffi();
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_axis_tilt = $f->new('rm_measured');
        $axisTilt->fillC($c_axis_tilt);
        $c_axis_azimuth = $f->new('rm_measured');
        $axisAzimuth->fillC($c_axis_azimuth);
        $c_max_angle = $f->new('rm_measured');
        $maxAngle->fillC($c_max_angle);
        $c_gcr = $f->new('rm_measured');
        $gcr->fillC($c_gcr);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_rotation_u($c_solar_zenith, $c_solar_azimuth, $c_axis_tilt, $c_axis_azimuth, $c_max_angle, $c_gcr, $backtrack, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_tracker_rotation_f32_u`. */
    public static function trackerRotationF32Measured(Measured $solarZenith, Measured $solarAzimuth, Measured $axisTilt, Measured $axisAzimuth, Measured $maxAngle, Measured $gcr, int $backtrack): MeasuredOut
    {
        $f = Library::ffi();
        $c_solar_zenith = $f->new('rm_measured_f32');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured_f32');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_axis_tilt = $f->new('rm_measured_f32');
        $axisTilt->fillC($c_axis_tilt);
        $c_axis_azimuth = $f->new('rm_measured_f32');
        $axisAzimuth->fillC($c_axis_azimuth);
        $c_max_angle = $f->new('rm_measured_f32');
        $maxAngle->fillC($c_max_angle);
        $c_gcr = $f->new('rm_measured_f32');
        $gcr->fillC($c_gcr);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_rotation_f32_u($c_solar_zenith, $c_solar_azimuth, $c_axis_tilt, $c_axis_azimuth, $c_max_angle, $c_gcr, $backtrack, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_analytic_sun_position_u`. */
    public static function analyticSunPositionMeasured(Measured $latitude, Measured $declination, Measured $hourAngle): AnalyticPositionMeasuredOut
    {
        $f = Library::ffi();
        $c_latitude = $f->new('rm_measured');
        $latitude->fillC($c_latitude);
        $c_declination = $f->new('rm_measured');
        $declination->fillC($c_declination);
        $c_hour_angle = $f->new('rm_measured');
        $hourAngle->fillC($c_hour_angle);
        $out = $f->new('rm_solar_analytic_position_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_analytic_sun_position_u($c_latitude, $c_declination, $c_hour_angle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return AnalyticPositionMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_analytic_sun_position_f32_u`. */
    public static function analyticSunPositionF32Measured(Measured $latitude, Measured $declination, Measured $hourAngle): AnalyticPositionMeasuredOut
    {
        $f = Library::ffi();
        $c_latitude = $f->new('rm_measured_f32');
        $latitude->fillC($c_latitude);
        $c_declination = $f->new('rm_measured_f32');
        $declination->fillC($c_declination);
        $c_hour_angle = $f->new('rm_measured_f32');
        $hourAngle->fillC($c_hour_angle);
        $out = $f->new('rm_solar_analytic_position_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_analytic_sun_position_f32_u($c_latitude, $c_declination, $c_hour_angle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return AnalyticPositionMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_tracker_surface_u`. */
    public static function trackerSurfaceMeasured(Measured $rotation, Measured $axisTilt, Measured $axisAzimuth): SurfaceOrientationMeasuredOut
    {
        $f = Library::ffi();
        $c_rotation = $f->new('rm_measured');
        $rotation->fillC($c_rotation);
        $c_axis_tilt = $f->new('rm_measured');
        $axisTilt->fillC($c_axis_tilt);
        $c_axis_azimuth = $f->new('rm_measured');
        $axisAzimuth->fillC($c_axis_azimuth);
        $out = $f->new('rm_solar_surface_orientation_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_surface_u($c_rotation, $c_axis_tilt, $c_axis_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return SurfaceOrientationMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_tracker_surface_f32_u`. */
    public static function trackerSurfaceF32Measured(Measured $rotation, Measured $axisTilt, Measured $axisAzimuth): SurfaceOrientationMeasuredOut
    {
        $f = Library::ffi();
        $c_rotation = $f->new('rm_measured_f32');
        $rotation->fillC($c_rotation);
        $c_axis_tilt = $f->new('rm_measured_f32');
        $axisTilt->fillC($c_axis_tilt);
        $c_axis_azimuth = $f->new('rm_measured_f32');
        $axisAzimuth->fillC($c_axis_azimuth);
        $out = $f->new('rm_solar_surface_orientation_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_tracker_surface_f32_u($c_rotation, $c_axis_tilt, $c_axis_azimuth, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return SurfaceOrientationMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_airmass_kasten1966_u`. */
    public static function airmassKasten1966Measured(Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_airmass_kasten1966_u($c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_airmass_kasten1966_f32_u`. */
    public static function airmassKasten1966F32Measured(Measured $zenith): MeasuredOut
    {
        $f = Library::ffi();
        $c_zenith = $f->new('rm_measured_f32');
        $zenith->fillC($c_zenith);
        $out = $f->new('rm_measured_out_f32');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_airmass_kasten1966_f32_u($c_zenith, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_perez_components_u`. */
    public static function perezComponentsMeasured(Measured $surfaceTilt, Measured $surfaceAzimuth, Measured $solarZenith, Measured $solarAzimuth, Measured $dni, Measured $dhi, Measured $dniExtra, Measured $airmassAbsolute): PerezPartsMeasuredOut
    {
        $f = Library::ffi();
        $c_surface_tilt = $f->new('rm_measured');
        $surfaceTilt->fillC($c_surface_tilt);
        $c_surface_azimuth = $f->new('rm_measured');
        $surfaceAzimuth->fillC($c_surface_azimuth);
        $c_solar_zenith = $f->new('rm_measured');
        $solarZenith->fillC($c_solar_zenith);
        $c_solar_azimuth = $f->new('rm_measured');
        $solarAzimuth->fillC($c_solar_azimuth);
        $c_dni = $f->new('rm_measured');
        $dni->fillC($c_dni);
        $c_dhi = $f->new('rm_measured');
        $dhi->fillC($c_dhi);
        $c_dni_extra = $f->new('rm_measured');
        $dniExtra->fillC($c_dni_extra);
        $c_airmass_absolute = $f->new('rm_measured');
        $airmassAbsolute->fillC($c_airmass_absolute);
        $out = $f->new('rm_solar_perez_parts_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_perez_components_u($c_surface_tilt, $c_surface_azimuth, $c_solar_zenith, $c_solar_azimuth, $c_dni, $c_dhi, $c_dni_extra, $c_airmass_absolute, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return PerezPartsMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_spa_geocentric_u`. */
    public static function spaGeocentricMeasured(Measured $jd, Measured $deltaT): GeocentricMeasuredOut
    {
        $f = Library::ffi();
        $c_jd = $f->new('rm_measured');
        $jd->fillC($c_jd);
        $c_delta_t = $f->new('rm_measured');
        $deltaT->fillC($c_delta_t);
        $out = $f->new('rm_solar_geocentric_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_spa_geocentric_u($c_jd, $c_delta_t, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return GeocentricMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_solar_position_u`. */
    public static function solarPositionMeasured(Measured $jd, Measured $deltaT, SiteMeasured $site): TopocentricMeasuredOut
    {
        $f = Library::ffi();
        $c_jd = $f->new('rm_measured');
        $jd->fillC($c_jd);
        $c_delta_t = $f->new('rm_measured');
        $deltaT->fillC($c_delta_t);
        $c_site = $f->new('rm_solar_site_measured');
        $site->fillC($c_site);
        $out = $f->new('rm_solar_topocentric_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_solar_position_u($c_jd, $c_delta_t, \FFI::addr($c_site), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return TopocentricMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_spa_topocentric_u`. */
    public static function spaTopocentricMeasured(GeocentricMeasured $geocentric, SiteMeasured $site): TopocentricMeasuredOut
    {
        $f = Library::ffi();
        $c_geocentric = $f->new('rm_solar_geocentric_measured');
        $geocentric->fillC($c_geocentric);
        $c_site = $f->new('rm_solar_site_measured');
        $site->fillC($c_site);
        $out = $f->new('rm_solar_topocentric_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_spa_topocentric_u(\FFI::addr($c_geocentric), \FFI::addr($c_site), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return TopocentricMeasuredOut::fromC($out);
    }

    /** Call the C function `rm_solar_sun_rise_transit_set_u`. */
    public static function sunRiseTransitSetMeasured(Measured $jd0hUt, Measured $deltaT, SiteMeasured $site): SunTimesMeasuredOut
    {
        $f = Library::ffi();
        $c_jd_0h_ut = $f->new('rm_measured');
        $jd0hUt->fillC($c_jd_0h_ut);
        $c_delta_t = $f->new('rm_measured');
        $deltaT->fillC($c_delta_t);
        $c_site = $f->new('rm_solar_site_measured');
        $site->fillC($c_site);
        $out = $f->new('rm_solar_sun_times_measured_out');
        $detail = $f->new('rm_solar_error_detail');
        $code = $f->rm_solar_sun_rise_transit_set_u($c_jd_0h_ut, $c_delta_t, \FFI::addr($c_site), \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SolarException::fromDetail($code, $detail);
        }
        return SunTimesMeasuredOut::fromC($out);
    }
}
