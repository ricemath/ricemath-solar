Imports System
Imports System.Globalization
Imports RiceMath.Solar

Module Program
    Sub Main()
        Console.WriteLine("Julian day: " & Solar.JulianDay(2000, 1UI, 1.5).ToString("F1", CultureInfo.InvariantCulture))
        Try
            Solar.RelativeAirMass(-1.0)
        Catch problem As SolarException
            Console.WriteLine(problem.Kind.ToString() & ": " & problem.Field)
        End Try
    End Sub
End Module
