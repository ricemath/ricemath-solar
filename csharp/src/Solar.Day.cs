using System.Runtime.InteropServices;
using System.Runtime.CompilerServices;

namespace RiceMath.Solar;

/// <summary>A panel: angles in degrees, area in square metres, efficiency as a fraction.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Panel(double Tilt, double Azimuth, double AreaM2, double Efficiency);

/// <summary>Clear sky inputs: turbidity, albedo, solar constant in W/m² and delta T in seconds.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct ClearSky(double LinkeTurbidity, double Albedo, double SolarConstant, double DeltaT);

[StructLayout(LayoutKind.Sequential)]
internal struct DayRecord
{
    public double Beam, SkyDiffuse, GroundReflected, PlaneEnergy, HorizontalEnergy;
    public double PeakIrradiance, PeakHour, SunHours, OutputKwh;
    public int HasPeakHour;
}

/// <summary>Daily energies in Wh/m², peak in W/m², local peak hour, sun hours and output in kWh.</summary>
public readonly record struct PanelEnergyDayResult(double Beam, double SkyDiffuse, double GroundReflected,
    double PlaneEnergy, double HorizontalEnergy, double PeakIrradiance, double? PeakHour, double SunHours, double OutputKwh);

internal static partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_solar_panel_energy_day(int year, uint month, uint day, double utcOffsetHours,
        in Site site, in Panel panel, in ClearSky sky, uint steps, out DayRecord result, ref ErrorDetail detail);
}

public static partial class Solar
{
    /// <summary>Integrates clear sky sunlight over one local day. Steps must be in [24, 86400].</summary>
    public static PanelEnergyDayResult PanelEnergyDay(int year, uint month, uint day, double utcOffsetHours,
        Site site, Panel panel, ClearSky sky, uint steps)
    {
        var detail = default(ErrorDetail);
        int status = Native.rm_solar_panel_energy_day(year, month, day, utcOffsetHours,
            in site, in panel, in sky, steps, out DayRecord result, ref detail);
        if (status != 0)
        {
            throw new SolarException(status, in detail);
        }

        return new(result.Beam, result.SkyDiffuse, result.GroundReflected, result.PlaneEnergy,
            result.HorizontalEnergy, result.PeakIrradiance, result.HasPeakHour != 0 ? result.PeakHour : null,
            result.SunHours, result.OutputKwh);
    }
}
