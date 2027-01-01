using System.Diagnostics;
using System.Globalization;

namespace RiceMath.Solar.Tests;

/// <summary>Replay native daily records, including summer, winter, coarse steps and polar night.</summary>
public static class DayTests
{
    /// <summary>Given native records, when the binding runs, then all result bits and absent peaks match.</summary>
    public static void Replay()
    {
        var start = new ProcessStartInfo("nice") { RedirectStandardOutput = true };
        foreach (string arg in new[] { "-n", "10", "cargo", "run", "--offline", "--locked", "-j", "2", "--quiet", "--example", "panel_energy_day_records" })
        {
            start.ArgumentList.Add(arg);
        }
        using var process = Process.Start(start) ?? throw new InvalidOperationException("native records did not start");
        string records = process.StandardOutput.ReadToEnd();
        if (!process.WaitForExit(50_000) || process.ExitCode != 0)
        {
            throw new InvalidOperationException("native records failed");
        }
        foreach (string line in records.Trim().Split('\n'))
        {
            double[] a = line.Split((char[]?)null, StringSplitOptions.RemoveEmptyEntries)
                .Select(s => BitConverter.UInt64BitsToDouble(ulong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();
            var site = new Site(a[4], a[5], a[6], a[7], a[8], a[9]);
            var panel = new Panel(a[10], a[11], a[12], a[13]);
            var sky = new ClearSky(a[14], a[15], a[16], a[17]);
            var result = Solar.PanelEnergyDay((int)a[0], (uint)a[1], (uint)a[2], a[3], site, panel, sky, (uint)a[18]);
            double[] actual = [result.Beam, result.SkyDiffuse, result.GroundReflected, result.PlaneEnergy,
                result.HorizontalEnergy, result.PeakIrradiance, result.PeakHour ?? double.NaN, result.SunHours, result.OutputKwh];
            for (int i = 0; i < actual.Length; i++)
            {
                if (!(double.IsNaN(actual[i]) && double.IsNaN(a[19 + i])) &&
                    BitConverter.DoubleToInt64Bits(actual[i]) != BitConverter.DoubleToInt64Bits(a[19 + i]))
                {
                    throw new InvalidOperationException("daily result differs at field " + i);
                }
            }
            try
            {
                Solar.PanelEnergyDay((int)a[0], 13, 1, a[3], site, panel, sky, 24);
                throw new InvalidOperationException("invalid month accepted");
            }
            catch (SolarException) { }
        }
    }
}
