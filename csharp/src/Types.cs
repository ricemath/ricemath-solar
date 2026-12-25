// Generated from capi/include/ricemath_solar.h.
using System.Runtime.InteropServices;

namespace RiceMath.Solar;

/// <summary>Record of the C struct rm_solar_site.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Site(double Latitude, double Longitude, double Elevation, double Pressure, double Temperature, double AtmosphericRefraction);

/// <summary>Record of the C struct rm_solar_geocentric.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Geocentric(double HeliocentricLongitude, double HeliocentricLatitude, double RadiusVector, double NutationLongitude, double NutationObliquity, double TrueObliquity, double ApparentLongitude, double ApparentSiderealTime, double RightAscension, double Declination, double EquationOfTime);

/// <summary>Record of the C struct rm_solar_topocentric.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Topocentric(double HourAngle, double RightAscension, double Declination, double ElevationUncorrected, double Elevation, double Zenith, double Azimuth);

/// <summary>Record of the C struct rm_solar_components.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Components(double Ghi, double Dni, double Dhi);

/// <summary>Record of the C struct rm_solar_components_f32.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ComponentsF32(float Ghi, float Dni, float Dhi);

/// <summary>Record of the C struct rm_solar_perez_parts.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PerezParts(double Isotropic, double Circumsolar, double Horizon);

/// <summary>Record of the C struct rm_solar_perez_parts_f32.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PerezPartsF32(float Isotropic, float Circumsolar, float Horizon);

/// <summary>Record of the C struct rm_solar_surface_orientation.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SurfaceOrientation(double SurfaceTilt, double SurfaceAzimuth);

/// <summary>Record of the C struct rm_solar_surface_orientation_f32.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SurfaceOrientationF32(float SurfaceTilt, float SurfaceAzimuth);

/// <summary>Record of the C struct rm_solar_sun_times.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SunTimes(double Transit, double Sunrise, double Sunset);

/// <summary>Record of the C struct rm_solar_analytic_position.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct AnalyticPosition(double Zenith, double Azimuth);

/// <summary>Record of the C struct rm_solar_analytic_position_f32.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct AnalyticPositionF32(float Zenith, float Azimuth);

/// <summary>Record of the C struct rm_solar_desoto.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct DesotoParameters(double Il, double I0, double A, double Rs, double Rsh);

/// <summary>Record of the C struct rm_solar_desoto_f32.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct DesotoParametersF32(float Il, float I0, float A, float Rs, float Rsh);

/// <summary>Record of the C struct rm_solar_max_power.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct MaxPowerPoint(double VMp, double IMp, double PMp, double ISc, double VOc, double FillFactor);

/// <summary>Record of the C struct rm_solar_max_power_f32.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct MaxPowerPointF32(float VMp, float IMp, float PMp, float ISc, float VOc, float FillFactor);
