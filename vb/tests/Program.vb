Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Solar

' Plain console tests for the Visual Basic calls. The exit code is not zero when a check fails.
' Run from the repository root with RICEMATH_SOLAR_LIB and RICEMATH_SOLAR_RESULTS set.
Module Program
    Function Main(args As String()) As Integer
        Try
            Dim mode As String = If(args.Length > 0, args(0), "all")
            If mode = "all" OrElse mode = "numbers" Then NumbersAndSingle()
            If mode = "all" OrElse mode = "replay" Then Replay()
            If mode = "all" OrElse mode = "measured" Then MeasuredReplay()
            If mode = "all" OrElse mode = "errors" Then Errors()
            If mode = "all" OrElse mode = "page" Then Page()
            Console.WriteLine("ALL VISUAL BASIC TESTS PASSED (" & mode & ")")
            Return 0
        Catch problem As Exception
            Console.Error.WriteLine("FAILED: " & problem.ToString())
            Return 1
        End Try
    End Function

    Private Sub Check(condition As Boolean, message As String)
        If Not condition Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Parse(text As String) As Double
        Select Case text.ToLowerInvariant()
            Case "nan" : Return Double.NaN
            Case "inf", "+inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    ' Numbers only (Double) and Single: the rows and the tolerance of the C# test of disc.tsv.
    Private Sub NumbersAndSingle()
        For Each file As String In {"tests/data/disc.tsv", "tests/data/disc_f32.tsv"}
            Dim isSingle As Boolean = file.EndsWith("_f32.tsv", StringComparison.Ordinal)
            Dim eps As Double = If(isSingle, CDbl(MathF.BitIncrement(1.0F) - 1.0F), Math.BitIncrement(1.0) - 1.0)
            Dim rows As Integer = 0
            Dim invalid As Integer = 0
            For Each line As String In System.IO.File.ReadAllLines(file)
                If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then Continue For
                Dim c As String() = line.Split(vbTab(0))
                Dim a(9) As Double
                Dim n As Integer = 0
                While n < 10 AndAlso c(2 + n) <> "-"
                    a(n) = Parse(c(2 + n))
                    n += 1
                End While
                Dim got As Double = 0.0
                Dim failed As Boolean = False
                Try
                    got = Call3(c(0), a, isSingle)
                Catch problem As SolarException
                    failed = True
                    Check(problem.Kind = SolarErrorKind.InvalidInput, "kind " & line)
                End Try
                If c(12) <> "-" Then
                    Check(failed, "expected rejection " & line)
                    invalid += 1
                Else
                    Check(Not failed, "unexpected rejection " & line)
                    Dim tolerance As Double = Parse(c(16)) * eps * Parse(c(15))
                    Check(Math.Abs(got - Parse(c(13))) <= tolerance, "value differs " & line)
                End If
                rows += 1
            Next
            Check(rows > 100 AndAlso invalid > 0, "rows of " & file)
            Console.WriteLine("numbers " & file & ": " & rows.ToString(CultureInfo.InvariantCulture) & " rows agree")
        Next
    End Sub

    Private Function Call3(name As String, a As Double(), isSingle As Boolean) As Double
        Select Case name
            Case "airmass_kasten1966"
                Return If(isSingle, CDbl(Solar.AirmassKasten1966(CSng(a(0)))), Solar.AirmassKasten1966(a(0)))
            Case "disc_kn"
                Return If(isSingle, CDbl(Solar.DiscKn(CSng(a(0)), CSng(a(1)))), Solar.DiscKn(a(0), a(1)))
            Case "disc"
                Return If(isSingle, CDbl(Solar.Disc(CSng(a(0)), CSng(a(1)), CSng(a(2)), CSng(a(3)))), Solar.Disc(a(0), a(1), a(2), a(3)))
            Case Else
                Throw New InvalidOperationException("unknown function " & name)
        End Select
    End Function

    Private Function Bits(text As String) As Double()
        If text = "-" Then Return New Double() {}
        Return text.Split(","c).Select(Function(s) BitConverter.UInt64BitsToDouble(ULong.Parse(s, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray()
    End Function

    Private Sub SameBits(actual As Double(), expected As Double(), where As String)
        Check(actual.Length = expected.Length, "length " & where)
        For i As Integer = 0 To actual.Length - 1
            Check(BitConverter.DoubleToInt64Bits(actual(i)) = BitConverter.DoubleToInt64Bits(expected(i)), "bits differ " & where)
        Next
    End Sub

    ' Array form (TableIam) and structure forms (SolarPosition, Site) against the stream of the C# replay.
    Private Sub Replay()
        Dim source As String = System.IO.File.ReadAllText("wasm/src/lib.rs").Split(New String() {"];"}, 2, StringSplitOptions.None)(0)
        Dim names As List(Of String) = Regex.Matches(source, "c""(\w+)""").Select(Function(m) m.Groups(1).Value).ToList()
        Dim table As Integer = 0
        Dim position As Integer = 0
        For Each line As String In System.IO.File.ReadAllLines(Environment.GetEnvironmentVariable("RICEMATH_SOLAR_RESULTS"))
            If line.StartsWith("END ", StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            If c(1) <> "f64" OrElse c(6) <> "0" Then Continue For
            Dim name As String = names(Integer.Parse(c(2), CultureInfo.InvariantCulture))
            Dim flat As Double() = Bits(c(4))
            If name = "table_iam" Then
                Dim n As Integer = (flat.Length - 1) \ 2
                Dim result As Double = Solar.TableIam(flat(0), flat.Skip(1).Take(n).ToArray(), flat.Skip(1 + n).ToArray())
                SameBits({result}, Bits(c(5)), line)
                table += 1
            ElseIf name = "solar_position" Then
                Dim site As New Site(flat(2), flat(3), flat(4), flat(5), flat(6), flat(7))
                Dim r As Topocentric = Solar.SolarPosition(flat(0), flat(1), site)
                SameBits({r.HourAngle, r.RightAscension, r.Declination, r.ElevationUncorrected, r.Elevation, r.Zenith, r.Azimuth}, Bits(c(5)), line)
                position += 1
            End If
        Next
        Check(table > 0 AndAlso position > 0, "no replay rows: " & table.ToString(CultureInfo.InvariantCulture) & " " & position.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine("replay: " & table.ToString(CultureInfo.InvariantCulture) & " array rows and " & position.ToString(CultureInfo.InvariantCulture) & " structure rows agree bit for bit")
    End Sub

    Private Function Close(got As Double, want As Double) As Boolean
        Return got = want OrElse Math.Abs(got - want) <= 1.0E-9 * Math.Abs(want)
    End Function

    ' Measured number with a standard deviation: the rows of uncertain_reference.tsv.
    Private Sub MeasuredReplay()
        Dim replayed As Integer = 0
        For Each line As String In System.IO.File.ReadAllLines("tests/data/uncertain_reference.tsv").Skip(1)
            Dim f As String() = line.Split(vbTab(0))
            If f(0) <> "faiman_temperature" Then Continue For
            Dim m(4) As Measured
            For i As Integer = 0 To 4
                m(i) = New Measured(Parse(f(2 + i)), Parse(f(9 + i)))
            Next
            Dim r As UncertainResult = Solar.FaimanTemperature(m(0), m(1), m(2), m(3), m(4))
            If Not r.Warnings.Any(Function(w) w.Contains("seam", StringComparison.Ordinal)) Then
                Check(Close(r.StdDev, Parse(f(23))), "StdDev of point " & f(1))
                For i As Integer = 0 To 4
                    Dim big As Double = Enumerable.Range(0, 5).Max(Function(k) Math.Abs(Parse(f(16 + k))))
                    Check(Math.Abs(r.Gradient(i) - Parse(f(16 + i))) <= Math.Max(1.0E-9 * Math.Abs(Parse(f(16 + i))), 1.0E-12 * big), "gradient of point " & f(1))
                Next
            End If
            replayed += 1
        Next
        Check(replayed > 0, "no measured rows")
        Console.WriteLine("measured: " & replayed.ToString(CultureInfo.InvariantCulture) & " rows agree")
    End Sub

    ' A rejected input: the exception has the kind and the field, and the process goes on.
    Private Sub Errors()
        Dim caught As SolarException = Nothing
        Try
            Solar.TableIam(20.0, New Double() {0.0, 90.0}, New Double() {1.0})
        Catch problem As SolarException
            caught = problem
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = SolarErrorKind.InvalidInput AndAlso caught.Field = "values", "kind and field")
        Check(caught.Reason.Length > 0, "reason")
        Dim again As SolarException = Nothing
        Try
            Solar.RelativeAirMass(-1.0)
        Catch problem As SolarException
            again = problem
        End Try
        Check(again IsNot Nothing AndAlso again.Field = "zenith", "zenith field")
        Check(Solar.JulianDay(2000, 1UI, 1.5) = 2451545.0, "process continues")
        Console.WriteLine("errors: kind and field ok")
    End Sub

    ' The page: the example runs and prints the text block; each function name of the table is in the assembly.
    Private Sub Page()
        Dim page As String = System.IO.File.ReadAllText("vb/README.md")
        Check(Not page.Split(ControlChars.Lf).Contains("<!-- package: in preparation -->"), "page still says in preparation")
        Dim code As Match = Regex.Match(page, "```vb\n(.*?)```", RegexOptions.Singleline)
        Dim output As Match = Regex.Match(page, "```text\n(.*?)```", RegexOptions.Singleline)
        Check(code.Success AndAlso output.Success, "page has no example or output")
        Dim file As String = System.IO.File.ReadAllText("vb/example/Program.vb").Replace(vbCrLf, vbLf)
        Check(file.Trim() = code.Groups(1).Value.Trim(), "vb/example/Program.vb is not the example of the page")
        Dim exe As String = Path.Combine(AppContext.BaseDirectory, "..", "Example", "Example.dll")
        Dim expected As String = output.Groups(1).Value.Trim().Replace(vbCrLf, vbLf)
        Dim given As String = Environment.GetEnvironmentVariable("RICEMATH_SOLAR_PAGE_OUTPUT")
        Check(given IsNot Nothing, "RICEMATH_SOLAR_PAGE_OUTPUT is not set")
        Check(System.IO.File.ReadAllText(given).Replace(vbCrLf, vbLf).Trim() = expected, "the example prints other text than the page")
        Dim methods As HashSet(Of String) = GetType(Solar).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim count As Integer = 0
        For Each row As Match In Regex.Matches(page, "^\| `(\w+)` \|", RegexOptions.Multiline)
            Check(methods.Contains(row.Groups(1).Value), "the page names " & row.Groups(1).Value & ", which the assembly does not have")
            count += 1
        Next
        Check(count > 50, "function table rows: " & count.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine("page: example output agrees, " & count.ToString(CultureInfo.InvariantCulture) & " names exist")
    End Sub
End Module
