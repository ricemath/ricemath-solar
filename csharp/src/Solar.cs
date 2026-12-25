// Generated from capi/include/ricemath_solar.h.

namespace RiceMath.Solar;

/// <summary>Solar position, clear sky, transposition, incidence angle and temperature calculations.</summary>
public static partial class Solar
{
    /// <summary>Calls the C function rm_solar_julian_day. The user page gives inputs, units and result.</summary>
    public static double JulianDay(int year, uint month, double day)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_julian_day(year, month, day, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_unix_to_julian_day. The user page gives inputs, units and result.</summary>
    public static double UnixToJulianDay(double seconds)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_unix_to_julian_day(seconds, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_spa_geocentric. The user page gives inputs, units and result.</summary>
    public static Geocentric SpaGeocentric(double jd, double deltaT)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_spa_geocentric(jd, deltaT, out Geocentric result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_spa_topocentric. The user page gives inputs, units and result.</summary>
    public static Topocentric SpaTopocentric(Geocentric geocentric, Site site)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_spa_topocentric(in geocentric, in site, out Topocentric result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_solar_position. The user page gives inputs, units and result.</summary>
    public static Topocentric SolarPosition(double jd, double deltaT, Site site)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_solar_position(jd, deltaT, in site, out Topocentric result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_cos_angle_of_incidence. The user page gives inputs, units and result.</summary>
    public static double CosAngleOfIncidence(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_cos_angle_of_incidence(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_cos_angle_of_incidence_f32. The user page gives inputs, units and result.</summary>
    public static float CosAngleOfIncidence(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_cos_angle_of_incidence_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_relative_air_mass. The user page gives inputs, units and result.</summary>
    public static double RelativeAirMass(double zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_relative_air_mass(zenith, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_relative_air_mass_f32. The user page gives inputs, units and result.</summary>
    public static float RelativeAirMass(float zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_relative_air_mass_f32(zenith, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_absolute_air_mass. The user page gives inputs, units and result.</summary>
    public static double AbsoluteAirMass(double relativeAirMass, double pressure)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_absolute_air_mass(relativeAirMass, pressure, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_absolute_air_mass_f32. The user page gives inputs, units and result.</summary>
    public static float AbsoluteAirMass(float relativeAirMass, float pressure)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_absolute_air_mass_f32(relativeAirMass, pressure, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_extraterrestrial_irradiance. The user page gives inputs, units and result.</summary>
    public static double ExtraterrestrialIrradiance(double dayOfYear, double solarConstant)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_extraterrestrial_irradiance(dayOfYear, solarConstant, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_extraterrestrial_irradiance_f32. The user page gives inputs, units and result.</summary>
    public static float ExtraterrestrialIrradiance(float dayOfYear, float solarConstant)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_extraterrestrial_irradiance_f32(dayOfYear, solarConstant, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_haurwitz_ghi. The user page gives inputs, units and result.</summary>
    public static double HaurwitzGhi(double zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_haurwitz_ghi(zenith, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_haurwitz_ghi_f32. The user page gives inputs, units and result.</summary>
    public static float HaurwitzGhi(float zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_haurwitz_ghi_f32(zenith, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ineichen_perez. The user page gives inputs, units and result.</summary>
    public static Components IneichenPerez(double zenith, double airMass, double linkeTurbidity, double altitude, double dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ineichen_perez(zenith, airMass, linkeTurbidity, altitude, dniExtra, out Components result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ineichen_perez_f32. The user page gives inputs, units and result.</summary>
    public static ComponentsF32 IneichenPerez(float zenith, float airMass, float linkeTurbidity, float altitude, float dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ineichen_perez_f32(zenith, airMass, linkeTurbidity, altitude, dniExtra, out ComponentsF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_clearness_index. The user page gives inputs, units and result.</summary>
    public static double ClearnessIndex(double ghi, double zenith, double dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_clearness_index(ghi, zenith, dniExtra, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_clearness_index_f32. The user page gives inputs, units and result.</summary>
    public static float ClearnessIndex(float ghi, float zenith, float dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_clearness_index_f32(ghi, zenith, dniExtra, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_airmass_kasten1966. The user page gives inputs, units and result.</summary>
    public static double AirmassKasten1966(double zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_airmass_kasten1966(zenith, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_airmass_kasten1966_f32. The user page gives inputs, units and result.</summary>
    public static float AirmassKasten1966(float zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_airmass_kasten1966_f32(zenith, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_disc_kn. The user page gives inputs, units and result.</summary>
    public static double DiscKn(double kt, double airmass)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_disc_kn(kt, airmass, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_disc_kn_f32. The user page gives inputs, units and result.</summary>
    public static float DiscKn(float kt, float airmass)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_disc_kn_f32(kt, airmass, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_disc. The user page gives inputs, units and result.</summary>
    public static double Disc(double ghi, double zenith, double i0Normal, double airmassAbsolute)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_disc(ghi, zenith, i0Normal, airmassAbsolute, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_disc_f32. The user page gives inputs, units and result.</summary>
    public static float Disc(float ghi, float zenith, float i0Normal, float airmassAbsolute)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_disc_f32(ghi, zenith, i0Normal, airmassAbsolute, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_erbs_diffuse_fraction. The user page gives inputs, units and result.</summary>
    public static double ErbsDiffuseFraction(double clearnessIndex)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_erbs_diffuse_fraction(clearnessIndex, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_erbs_diffuse_fraction_f32. The user page gives inputs, units and result.</summary>
    public static float ErbsDiffuseFraction(float clearnessIndex)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_erbs_diffuse_fraction_f32(clearnessIndex, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_erbs. The user page gives inputs, units and result.</summary>
    public static Components Erbs(double ghi, double zenith, double dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_erbs(ghi, zenith, dniExtra, out Components result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_erbs_f32. The user page gives inputs, units and result.</summary>
    public static ComponentsF32 Erbs(float ghi, float zenith, float dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_erbs_f32(ghi, zenith, dniExtra, out ComponentsF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_isotropic_sky_diffuse. The user page gives inputs, units and result.</summary>
    public static double IsotropicSkyDiffuse(double surfaceTilt, double dhi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_isotropic_sky_diffuse(surfaceTilt, dhi, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_isotropic_sky_diffuse_f32. The user page gives inputs, units and result.</summary>
    public static float IsotropicSkyDiffuse(float surfaceTilt, float dhi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_isotropic_sky_diffuse_f32(surfaceTilt, dhi, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ground_diffuse. The user page gives inputs, units and result.</summary>
    public static double GroundDiffuse(double surfaceTilt, double ghi, double albedo)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ground_diffuse(surfaceTilt, ghi, albedo, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ground_diffuse_f32. The user page gives inputs, units and result.</summary>
    public static float GroundDiffuse(float surfaceTilt, float ghi, float albedo)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ground_diffuse_f32(surfaceTilt, ghi, albedo, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_beam_component. The user page gives inputs, units and result.</summary>
    public static double BeamComponent(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_beam_component(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_beam_component_f32. The user page gives inputs, units and result.</summary>
    public static float BeamComponent(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_beam_component_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_hay_davies_sky_diffuse. The user page gives inputs, units and result.</summary>
    public static double HayDaviesSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double dhi, double dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_hay_davies_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_hay_davies_sky_diffuse_f32. The user page gives inputs, units and result.</summary>
    public static float HayDaviesSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float dhi, float dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_hay_davies_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ashrae_iam. The user page gives inputs, units and result.</summary>
    public static double AshraeIam(double aoi, double b0)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ashrae_iam(aoi, b0, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ashrae_iam_f32. The user page gives inputs, units and result.</summary>
    public static float AshraeIam(float aoi, float b0)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ashrae_iam_f32(aoi, b0, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_martin_ruiz_iam. The user page gives inputs, units and result.</summary>
    public static double MartinRuizIam(double aoi, double aR)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_martin_ruiz_iam(aoi, aR, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_martin_ruiz_iam_f32. The user page gives inputs, units and result.</summary>
    public static float MartinRuizIam(float aoi, float aR)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_martin_ruiz_iam_f32(aoi, aR, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_physical_iam. The user page gives inputs, units and result.</summary>
    public static double PhysicalIam(double aoi, double n, double extinction, double thickness)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_physical_iam(aoi, n, extinction, thickness, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_physical_iam_f32. The user page gives inputs, units and result.</summary>
    public static float PhysicalIam(float aoi, float n, float extinction, float thickness)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_physical_iam_f32(aoi, n, extinction, thickness, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sandia_module_temperature. The user page gives inputs, units and result.</summary>
    public static double SandiaModuleTemperature(double poaGlobal, double tempAir, double windSpeed, double a, double b)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sandia_module_temperature(poaGlobal, tempAir, windSpeed, a, b, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sandia_module_temperature_f32. The user page gives inputs, units and result.</summary>
    public static float SandiaModuleTemperature(float poaGlobal, float tempAir, float windSpeed, float a, float b)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sandia_module_temperature_f32(poaGlobal, tempAir, windSpeed, a, b, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sandia_cell_temperature. The user page gives inputs, units and result.</summary>
    public static double SandiaCellTemperature(double poaGlobal, double tempAir, double windSpeed, double a, double b, double deltaT)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sandia_cell_temperature(poaGlobal, tempAir, windSpeed, a, b, deltaT, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sandia_cell_temperature_f32. The user page gives inputs, units and result.</summary>
    public static float SandiaCellTemperature(float poaGlobal, float tempAir, float windSpeed, float a, float b, float deltaT)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sandia_cell_temperature_f32(poaGlobal, tempAir, windSpeed, a, b, deltaT, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_faiman_temperature. The user page gives inputs, units and result.</summary>
    public static double FaimanTemperature(double poaGlobal, double tempAir, double windSpeed, double u0, double u1)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_faiman_temperature(poaGlobal, tempAir, windSpeed, u0, u1, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_faiman_temperature_f32. The user page gives inputs, units and result.</summary>
    public static float FaimanTemperature(float poaGlobal, float tempAir, float windSpeed, float u0, float u1)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_faiman_temperature_f32(poaGlobal, tempAir, windSpeed, u0, u1, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_pvsyst_temperature. The user page gives inputs, units and result.</summary>
    public static double PvsystTemperature(double poaGlobal, double tempAir, double windSpeed, double uC, double uV, double moduleEfficiency, double alphaAbsorption)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_pvsyst_temperature(poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_pvsyst_temperature_f32. The user page gives inputs, units and result.</summary>
    public static float PvsystTemperature(float poaGlobal, float tempAir, float windSpeed, float uC, float uV, float moduleEfficiency, float alphaAbsorption)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_pvsyst_temperature_f32(poaGlobal, tempAir, windSpeed, uC, uV, moduleEfficiency, alphaAbsorption, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_delta_t. The user page gives inputs, units and result.</summary>
    public static double DeltaT(double year)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_delta_t(year, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_delta_t_f32. The user page gives inputs, units and result.</summary>
    public static float DeltaT(float year)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_delta_t_f32(year, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ross_temperature. The user page gives inputs, units and result.</summary>
    public static double RossTemperature(double poaGlobal, double tempAir, double noct)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ross_temperature(poaGlobal, tempAir, noct, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_ross_temperature_f32. The user page gives inputs, units and result.</summary>
    public static float RossTemperature(float poaGlobal, float tempAir, float noct)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_ross_temperature_f32(poaGlobal, tempAir, noct, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_noct_simple_temperature. The user page gives inputs, units and result.</summary>
    public static double NoctSimpleTemperature(double poaGlobal, double tempAir, double noct, double moduleEfficiency, double transmittanceAbsorptance)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_noct_simple_temperature(poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_noct_simple_temperature_f32. The user page gives inputs, units and result.</summary>
    public static float NoctSimpleTemperature(float poaGlobal, float tempAir, float noct, float moduleEfficiency, float transmittanceAbsorptance)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_noct_simple_temperature_f32(poaGlobal, tempAir, noct, moduleEfficiency, transmittanceAbsorptance, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_generic_linear_temperature. The user page gives inputs, units and result.</summary>
    public static double GenericLinearTemperature(double poaGlobal, double tempAir, double windSpeed, double uConst, double duWind, double moduleEfficiency, double absorptance)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_generic_linear_temperature(poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_generic_linear_temperature_f32. The user page gives inputs, units and result.</summary>
    public static float GenericLinearTemperature(float poaGlobal, float tempAir, float windSpeed, float uConst, float duWind, float moduleEfficiency, float absorptance)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_generic_linear_temperature_f32(poaGlobal, tempAir, windSpeed, uConst, duWind, moduleEfficiency, absorptance, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_boland_diffuse_fraction. The user page gives inputs, units and result.</summary>
    public static double BolandDiffuseFraction(double clearnessIndex, double a, double b)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_boland_diffuse_fraction(clearnessIndex, a, b, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_boland_diffuse_fraction_f32. The user page gives inputs, units and result.</summary>
    public static float BolandDiffuseFraction(float clearnessIndex, float a, float b)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_boland_diffuse_fraction_f32(clearnessIndex, a, b, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_boland. The user page gives inputs, units and result.</summary>
    public static Components Boland(double ghi, double zenith, double dniExtra, double a, double b)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_boland(ghi, zenith, dniExtra, a, b, out Components result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_boland_f32. The user page gives inputs, units and result.</summary>
    public static ComponentsF32 Boland(float ghi, float zenith, float dniExtra, float a, float b)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_boland_f32(ghi, zenith, dniExtra, a, b, out ComponentsF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_orgill_hollands_diffuse_fraction. The user page gives inputs, units and result.</summary>
    public static double OrgillHollandsDiffuseFraction(double clearnessIndex)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_orgill_hollands_diffuse_fraction(clearnessIndex, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_orgill_hollands_diffuse_fraction_f32. The user page gives inputs, units and result.</summary>
    public static float OrgillHollandsDiffuseFraction(float clearnessIndex)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_orgill_hollands_diffuse_fraction_f32(clearnessIndex, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_orgill_hollands. The user page gives inputs, units and result.</summary>
    public static Components OrgillHollands(double ghi, double zenith, double dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_orgill_hollands(ghi, zenith, dniExtra, out Components result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_orgill_hollands_f32. The user page gives inputs, units and result.</summary>
    public static ComponentsF32 OrgillHollands(float ghi, float zenith, float dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_orgill_hollands_f32(ghi, zenith, dniExtra, out ComponentsF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_closure_dni. The user page gives inputs, units and result.</summary>
    public static double ClosureDni(double ghi, double dhi, double zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_closure_dni(ghi, dhi, zenith, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_closure_dni_f32. The user page gives inputs, units and result.</summary>
    public static float ClosureDni(float ghi, float dhi, float zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_closure_dni_f32(ghi, dhi, zenith, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_closure_ghi. The user page gives inputs, units and result.</summary>
    public static double ClosureGhi(double dni, double dhi, double zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_closure_ghi(dni, dhi, zenith, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_closure_ghi_f32. The user page gives inputs, units and result.</summary>
    public static float ClosureGhi(float dni, float dhi, float zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_closure_ghi_f32(dni, dhi, zenith, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_closure_dhi. The user page gives inputs, units and result.</summary>
    public static double ClosureDhi(double ghi, double dni, double zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_closure_dhi(ghi, dni, zenith, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_closure_dhi_f32. The user page gives inputs, units and result.</summary>
    public static float ClosureDhi(float ghi, float dni, float zenith)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_closure_dhi_f32(ghi, dni, zenith, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_clearsky_index. The user page gives inputs, units and result.</summary>
    public static double ClearskyIndex(double ghi, double clearskyGhi, double maxIndex)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_clearsky_index(ghi, clearskyGhi, maxIndex, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_clearsky_index_f32. The user page gives inputs, units and result.</summary>
    public static float ClearskyIndex(float ghi, float clearskyGhi, float maxIndex)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_clearsky_index_f32(ghi, clearskyGhi, maxIndex, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_tracker_ideal_rotation. The user page gives inputs, units and result.</summary>
    public static double TrackerIdealRotation(double solarZenith, double solarAzimuth, double axisTilt, double axisAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_tracker_ideal_rotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_tracker_ideal_rotation_f32. The user page gives inputs, units and result.</summary>
    public static float TrackerIdealRotation(float solarZenith, float solarAzimuth, float axisTilt, float axisAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_tracker_ideal_rotation_f32(solarZenith, solarAzimuth, axisTilt, axisAzimuth, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_profile_angle. The user page gives inputs, units and result.</summary>
    public static double ProfileAngle(double solarZenith, double solarAzimuth, double surfaceAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_profile_angle(solarZenith, solarAzimuth, surfaceAzimuth, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_profile_angle_f32. The user page gives inputs, units and result.</summary>
    public static float ProfileAngle(float solarZenith, float solarAzimuth, float surfaceAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_profile_angle_f32(solarZenith, solarAzimuth, surfaceAzimuth, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_masking_angle. The user page gives inputs, units and result.</summary>
    public static double MaskingAngle(double surfaceTilt, double gcr, double slantHeight)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_masking_angle(surfaceTilt, gcr, slantHeight, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_masking_angle_f32. The user page gives inputs, units and result.</summary>
    public static float MaskingAngle(float surfaceTilt, float gcr, float slantHeight)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_masking_angle_f32(surfaceTilt, gcr, slantHeight, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_row_shaded_fraction. The user page gives inputs, units and result.</summary>
    public static double RowShadedFraction(double profileAngle, double surfaceTilt, double gcr)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_row_shaded_fraction(profileAngle, surfaceTilt, gcr, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_row_shaded_fraction_f32. The user page gives inputs, units and result.</summary>
    public static float RowShadedFraction(float profileAngle, float surfaceTilt, float gcr)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_row_shaded_fraction_f32(profileAngle, surfaceTilt, gcr, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_masked_sky_view_factor. The user page gives inputs, units and result.</summary>
    public static double MaskedSkyViewFactor(double surfaceTilt, double maskingAngle)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_masked_sky_view_factor(surfaceTilt, maskingAngle, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_masked_sky_view_factor_f32. The user page gives inputs, units and result.</summary>
    public static float MaskedSkyViewFactor(float surfaceTilt, float maskingAngle)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_masked_sky_view_factor_f32(surfaceTilt, maskingAngle, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_tracker_rotation. The user page gives inputs, units and result.</summary>
    public static double TrackerRotation(double solarZenith, double solarAzimuth, double axisTilt, double axisAzimuth, double maxAngle, double gcr, bool backtrack)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_tracker_rotation(solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack ? 1 : 0, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_tracker_surface. The user page gives inputs, units and result.</summary>
    public static SurfaceOrientation TrackerSurface(double rotation, double axisTilt, double axisAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_tracker_surface(rotation, axisTilt, axisAzimuth, out SurfaceOrientation result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_tracker_rotation_f32. The user page gives inputs, units and result.</summary>
    public static float TrackerRotation(float solarZenith, float solarAzimuth, float axisTilt, float axisAzimuth, float maxAngle, float gcr, bool backtrack)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_tracker_rotation_f32(solarZenith, solarAzimuth, axisTilt, axisAzimuth, maxAngle, gcr, backtrack ? 1 : 0, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_tracker_surface_f32. The user page gives inputs, units and result.</summary>
    public static SurfaceOrientationF32 TrackerSurface(float rotation, float axisTilt, float axisAzimuth)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_tracker_surface_f32(rotation, axisTilt, axisAzimuth, out SurfaceOrientationF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_schlick_iam. The user page gives inputs, units and result.</summary>
    public static double SchlickIam(double aoi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_schlick_iam(aoi, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_schlick_iam_f32. The user page gives inputs, units and result.</summary>
    public static float SchlickIam(float aoi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_schlick_iam_f32(aoi, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_hour_angle. The user page gives inputs, units and result.</summary>
    public static double HourAngle(double hoursUt, double longitude, double equationOfTime)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_hour_angle(hoursUt, longitude, equationOfTime, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_hour_angle_f32. The user page gives inputs, units and result.</summary>
    public static float HourAngle(float hoursUt, float longitude, float equationOfTime)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_hour_angle_f32(hoursUt, longitude, equationOfTime, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sunset_hour_angle. The user page gives inputs, units and result.</summary>
    public static double SunsetHourAngle(double latitude, double declination)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sunset_hour_angle(latitude, declination, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sunset_hour_angle_f32. The user page gives inputs, units and result.</summary>
    public static float SunsetHourAngle(float latitude, float declination)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sunset_hour_angle_f32(latitude, declination, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_daily_extraterrestrial_horizontal. The user page gives inputs, units and result.</summary>
    public static double DailyExtraterrestrialHorizontal(double latitude, double declination, double dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_daily_extraterrestrial_horizontal(latitude, declination, dniExtra, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_daily_extraterrestrial_horizontal_f32. The user page gives inputs, units and result.</summary>
    public static float DailyExtraterrestrialHorizontal(float latitude, float declination, float dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_daily_extraterrestrial_horizontal_f32(latitude, declination, dniExtra, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_reindl_sky_diffuse. The user page gives inputs, units and result.</summary>
    public static double ReindlSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double ghi, double dhi, double dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_reindl_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_reindl_sky_diffuse_f32. The user page gives inputs, units and result.</summary>
    public static float ReindlSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float ghi, float dhi, float dniExtra)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_reindl_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, ghi, dhi, dniExtra, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_perez_sky_diffuse. The user page gives inputs, units and result.</summary>
    public static double PerezSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double dhi, double dniExtra, double airmassAbsolute)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_perez_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_perez_sky_diffuse_f32. The user page gives inputs, units and result.</summary>
    public static float PerezSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float dhi, float dniExtra, float airmassAbsolute)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_perez_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_perez_components. The user page gives inputs, units and result.</summary>
    public static PerezParts PerezComponents(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double dni, double dhi, double dniExtra, double airmassAbsolute)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_perez_components(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, out PerezParts result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_perez_components_f32. The user page gives inputs, units and result.</summary>
    public static PerezPartsF32 PerezComponents(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float dni, float dhi, float dniExtra, float airmassAbsolute)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_perez_components_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, dni, dhi, dniExtra, airmassAbsolute, out PerezPartsF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_klucher_sky_diffuse. The user page gives inputs, units and result.</summary>
    public static double KlucherSkyDiffuse(double surfaceTilt, double surfaceAzimuth, double solarZenith, double solarAzimuth, double ghi, double dhi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_klucher_sky_diffuse(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_klucher_sky_diffuse_f32. The user page gives inputs, units and result.</summary>
    public static float KlucherSkyDiffuse(float surfaceTilt, float surfaceAzimuth, float solarZenith, float solarAzimuth, float ghi, float dhi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_klucher_sky_diffuse_f32(surfaceTilt, surfaceAzimuth, solarZenith, solarAzimuth, ghi, dhi, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_king_sky_diffuse. The user page gives inputs, units and result.</summary>
    public static double KingSkyDiffuse(double surfaceTilt, double solarZenith, double ghi, double dhi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_king_sky_diffuse(surfaceTilt, solarZenith, ghi, dhi, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_king_sky_diffuse_f32. The user page gives inputs, units and result.</summary>
    public static float KingSkyDiffuse(float surfaceTilt, float solarZenith, float ghi, float dhi)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_king_sky_diffuse_f32(surfaceTilt, solarZenith, ghi, dhi, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sun_rise_transit_set. The user page gives inputs, units and result.</summary>
    public static SunTimes SunRiseTransitSet(double jd0hUt, double deltaT, Site site)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sun_rise_transit_set(jd0hUt, deltaT, in site, out SunTimes result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_analytic_sun_position. The user page gives inputs, units and result.</summary>
    public static AnalyticPosition AnalyticSunPosition(double latitude, double declination, double hourAngle)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_analytic_sun_position(latitude, declination, hourAngle, out AnalyticPosition result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sapm_iam. The user page gives inputs, units and result.</summary>
    public static double SapmIam(double aoi, ReadOnlySpan<double> b)
    {
        if (b.Length != 6)
        {
            throw new ArgumentException("exactly six coefficients are required", nameof(b));
        }

        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sapm_iam(aoi, b, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_table_iam. The user page gives inputs, units and result.</summary>
    public static double TableIam(double aoi, ReadOnlySpan<double> angles, ReadOnlySpan<double> values)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_table_iam(aoi, angles, (uint)angles.Length, values, (uint)values.Length, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_analytic_sun_position_f32. The user page gives inputs, units and result.</summary>
    public static AnalyticPositionF32 AnalyticSunPosition(float latitude, float declination, float hourAngle)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_analytic_sun_position_f32(latitude, declination, hourAngle, out AnalyticPositionF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_sapm_iam_f32. The user page gives inputs, units and result.</summary>
    public static float SapmIam(float aoi, ReadOnlySpan<float> b)
    {
        if (b.Length != 6)
        {
            throw new ArgumentException("exactly six coefficients are required", nameof(b));
        }

        var detail = default(ErrorDetail);
        int status = Native.rm_solar_sapm_iam_f32(aoi, b, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_table_iam_f32. The user page gives inputs, units and result.</summary>
    public static float TableIam(float aoi, ReadOnlySpan<float> angles, ReadOnlySpan<float> values)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_table_iam_f32(aoi, angles, (uint)angles.Length, values, (uint)values.Length, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_desoto_parameters. The user page gives inputs, units and result.</summary>
    public static DesotoParameters DesotoParameters(double s, double tCell, double alphaSc, double aRef, double ilRef, double i0Ref, double rshRef, double rs, double egRef, double degDt)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_desoto_parameters(s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt, out DesotoParameters result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_desoto_parameters_f32. The user page gives inputs, units and result.</summary>
    public static DesotoParametersF32 DesotoParameters(float s, float tCell, float alphaSc, float aRef, float ilRef, float i0Ref, float rshRef, float rs, float egRef, float degDt)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_desoto_parameters_f32(s, tCell, alphaSc, aRef, ilRef, i0Ref, rshRef, rs, egRef, degDt, out DesotoParametersF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_current_at_voltage. The user page gives inputs, units and result.</summary>
    public static double CurrentAtVoltage(double v, double il, double i0, double a, double rs, double rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_current_at_voltage(v, il, i0, a, rs, rsh, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_current_at_voltage_f32. The user page gives inputs, units and result.</summary>
    public static float CurrentAtVoltage(float v, float il, float i0, float a, float rs, float rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_current_at_voltage_f32(v, il, i0, a, rs, rsh, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_voltage_at_current. The user page gives inputs, units and result.</summary>
    public static double VoltageAtCurrent(double i, double il, double i0, double a, double rs, double rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_voltage_at_current(i, il, i0, a, rs, rsh, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_voltage_at_current_f32. The user page gives inputs, units and result.</summary>
    public static float VoltageAtCurrent(float i, float il, float i0, float a, float rs, float rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_voltage_at_current_f32(i, il, i0, a, rs, rsh, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_open_circuit_voltage. The user page gives inputs, units and result.</summary>
    public static double OpenCircuitVoltage(double il, double i0, double a, double rs, double rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_open_circuit_voltage(il, i0, a, rs, rsh, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_open_circuit_voltage_f32. The user page gives inputs, units and result.</summary>
    public static float OpenCircuitVoltage(float il, float i0, float a, float rs, float rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_open_circuit_voltage_f32(il, i0, a, rs, rsh, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_short_circuit_current. The user page gives inputs, units and result.</summary>
    public static double ShortCircuitCurrent(double il, double i0, double a, double rs, double rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_short_circuit_current(il, i0, a, rs, rsh, out double result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_short_circuit_current_f32. The user page gives inputs, units and result.</summary>
    public static float ShortCircuitCurrent(float il, float i0, float a, float rs, float rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_short_circuit_current_f32(il, i0, a, rs, rsh, out float result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_max_power_point. The user page gives inputs, units and result.</summary>
    public static MaxPowerPoint MaxPowerPoint(double il, double i0, double a, double rs, double rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_max_power_point(il, i0, a, rs, rsh, out MaxPowerPoint result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rm_solar_max_power_point_f32. The user page gives inputs, units and result.</summary>
    public static MaxPowerPointF32 MaxPowerPoint(float il, float i0, float a, float rs, float rsh)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_max_power_point_f32(il, i0, a, rs, rsh, out MaxPowerPointF32 result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return result;
    }

}
