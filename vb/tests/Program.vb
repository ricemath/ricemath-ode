Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.Ode

' Plain program. One call of each form that the C# class has, compared with the C# replay rows.
Module Program
    Private Const WorkLenIndex As Integer = 4
    Private Const SolveIndex As Integer = 5
    Private Const HermiteIndex As Integer = 2
    Private Const ErrorNormIndex As Integer = 0

    Private failures As Integer

    Function Main(args As String()) As Integer
        If args.Length <> 2 Then
            Console.Error.WriteLine("usage: RiceMath.Ode.Vb.Tests <fixture_results.tsv> <vb/README.md>")
            Return 2
        End If

        Dim rows = ReadRows(args(0))
        NumbersOnly(FirstOk(rows, WorkLenIndex, "f64"))
        SingleForm(FirstOk(rows, ErrorNormIndex, "f32"))
        ArrayAndRecord(FirstSolve(rows, True))
        RecordForm(FirstOk(rows, HermiteIndex, "f64"))
        Rejected(FirstSolve(rows, False))
        NoMeasuredForm()
        PageNames(args(1))
        If failures <> 0 Then
            Console.Error.WriteLine("VB tests: " & failures.ToString(CultureInfo.InvariantCulture) & " failures")
            Return 1
        End If

        Console.WriteLine("VB tests: all checks passed")
        Return 0
    End Function

    Private Sub Fail(message As String)
        failures += 1
        Console.Error.WriteLine("FAIL: " & message)
    End Sub

    Private Class ReplayRow
        Friend Ty As String
        Friend Index As Integer
        Friend Data As Double()
        Friend Expected As Double()
        Friend Status As Integer
        Friend Field As String
    End Class

    Private Class Cursor
        Private ReadOnly data As Double()
        Private pos As Integer

        Friend Sub New(values As Double())
            data = values
        End Sub

        Friend Function Take() As Double
            Dim value = data(pos)
            pos += 1
            Return value
        End Function

        Friend Function Count() As Integer
            Return CInt(Take())
        End Function

        Friend Function Vector(n As Integer) As Double()
            Dim values(n - 1) As Double
            For i = 0 To n - 1
                values(i) = Take()
            Next
            Return values
        End Function

        Friend Function VectorSingle(n As Integer) As Single()
            Dim values(n - 1) As Single
            For i = 0 To n - 1
                values(i) = CSng(Take())
            Next
            Return values
        End Function
    End Class

    Private Function HexToDouble(text As String) As Double
        Return BitConverter.UInt64BitsToDouble(ULong.Parse(text, NumberStyles.HexNumber, CultureInfo.InvariantCulture))
    End Function

    Private Function Decode(text As String) As Double()
        If text = "-" Then
            Return Array.Empty(Of Double)()
        End If

        Dim parts = text.Split(","c)
        Dim values(parts.Length - 1) As Double
        For i = 0 To parts.Length - 1
            values(i) = HexToDouble(parts(i))
        Next
        Return values
    End Function

    Private Function ReadRows(path As String) As List(Of ReplayRow)
        Dim rows As New List(Of ReplayRow)()
        For Each line In File.ReadAllLines(path)
            If Not line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If

            Dim parts = line.Split(ChrW(9))
            rows.Add(New ReplayRow With {
                .Ty = parts(1),
                .Index = Integer.Parse(parts(2), CultureInfo.InvariantCulture),
                .Data = Decode(parts(4)),
                .Expected = Decode(parts(5)),
                .Status = Integer.Parse(parts(6), CultureInfo.InvariantCulture),
                .Field = parts(7)
            })
        Next
        Return rows
    End Function

    Private Function FirstOk(rows As List(Of ReplayRow), index As Integer, ty As String) As ReplayRow
        For Each row In rows
            If row.Index = index AndAlso row.Ty = ty AndAlso row.Status = 0 Then
                Return row
            End If
        Next
        Return Nothing
    End Function

    ' A decay row (problem 0, one state value) is the call OdeSimple can make.
    Private Function FirstSolve(rows As List(Of ReplayRow), ok As Boolean) As ReplayRow
        For Each row In rows
            If row.Index <> SolveIndex OrElse row.Ty <> "f64" Then
                Continue For
            End If
            If (row.Status = 0) <> ok OrElse row.Data.Length < 11 Then
                Continue For
            End If
            If CInt(row.Data(1)) <> 0 OrElse CInt(row.Data(9)) <> 1 Then
                Continue For
            End If
            Return row
        Next
        Return Nothing
    End Function

    Private Sub Same(got As Double, want As Double, label As String)
        If BitConverter.DoubleToInt64Bits(got) <> BitConverter.DoubleToInt64Bits(want) Then
            Fail(label)
        End If
    End Sub

    Private Sub SameAll(got As Double(), want As Double(), label As String)
        If got.Length <> want.Length Then
            Fail(label & " length")
            Return
        End If
        For i = 0 To want.Length - 1
            Same(got(i), want(i), label & " " & i.ToString(CultureInfo.InvariantCulture))
        Next
    End Sub

    ' Numbers only: WorkLen takes two integers and returns a length.
    Private Sub NumbersOnly(row As ReplayRow)
        If row Is Nothing Then
            Fail("no workLen row")
            Return
        End If
        Dim c As New Cursor(row.Data)
        Same(CDbl(Ode.WorkLen(c.Count(), c.Count())), row.Expected(0), "workLen")
    End Sub

    ' Single: the float ErrorNorm. The C# replay casts each stored number to Single.
    Private Sub SingleForm(row As ReplayRow)
        If row Is Nothing Then
            Fail("no errorNorm float row")
            Return
        End If
        Dim c As New Cursor(row.Data)
        Dim atol = CSng(c.Take())
        Dim rtol = CSng(c.Take())
        Dim n = c.Count()
        Dim err = c.VectorSingle(n)
        Dim y0 = c.VectorSingle(n)
        Dim y1 = c.VectorSingle(n)
        Same(CDbl(Ode.ErrorNorm(err.AsSpan(), y0.AsSpan(), y1.AsSpan(), atol, rtol)), row.Expected(0), "errorNorm")
    End Sub

    Private Sub Decay(t As Double, state As Double(), rate As Double())
        Dim time = t
        If time = time Then
            rate(0) = -state(0)
        End If
    End Sub

    Private Sub RunSolve(row As ReplayRow, ByRef state As Double(), ByRef stats As Stats)
        Dim c As New Cursor(row.Data)
        Dim method = CType(c.Count(), Method)
        Dim problem = c.Count()
        If problem <> 0 Then
            Throw New InvalidOperationException("not the decay problem")
        End If
        Dim t0 = c.Take()
        Dim t1 = c.Take()
        Dim options As New Options(c.Take(), c.Take(), c.Take(), c.Take(), CUInt(c.Count()))
        Dim n = c.Count()
        state = c.Vector(n)
        stats = OdeSimple.Solve(method, AddressOf Decay, t0, t1, state, options)
    End Sub

    ' Array: OdeSimple.Solve takes arrays. Record: Options in, Stats out.
    Private Sub ArrayAndRecord(row As ReplayRow)
        If row Is Nothing Then
            Fail("no solve row")
            Return
        End If
        Dim state As Double() = Nothing
        Dim stats As Stats = Nothing
        RunSolve(row, state, stats)
        Dim got(state.Length + 4) As Double
        For i = 0 To state.Length - 1
            got(i) = state(i)
        Next
        got(state.Length) = stats.Steps
        got(state.Length + 1) = stats.Accepted
        got(state.Length + 2) = stats.Rejected
        got(state.Length + 3) = stats.Evaluations
        got(state.Length + 4) = stats.Jacobians
        SameAll(got, row.Expected, "solve")
    End Sub

    ' The rejected solve row names the kind in the status and the field in the row.
    Private Sub Rejected(row As ReplayRow)
        If row Is Nothing Then
            Fail("no rejected solve row")
            Return
        End If
        Try
            Dim state As Double() = Nothing
            Dim stats As Stats = Nothing
            RunSolve(row, state, stats)
            Fail("rejected input was accepted")
        Catch ex As OdeException
            Dim kind = CInt(ex.Kind)
            If kind <> row.Status AndAlso kind <> (row.Status And 255) Then
                Fail("kind " & ex.Kind.ToString())
            End If
            If row.Field <> "-" AndAlso ex.Field <> row.Field Then
                Fail("field " & ex.Field)
            End If
        End Try
    End Sub

    ' Accepted is a record. Hermite reads that record. This is the structure form.
    Private Sub RecordForm(row As ReplayRow)
        If row Is Nothing Then
            Fail("no hermite row")
            Return
        End If
        Dim c As New Cursor(row.Data)
        Dim t = c.Take()
        Dim t0 = c.Take()
        Dim t1 = c.Take()
        Dim n = c.Count()
        Dim accepted As New Accepted(t0, t1, c.Vector(n), c.Vector(n), c.Vector(n), c.Vector(n))
        Dim output(n - 1) As Double
        Ode.Hermite(accepted, t, output.AsSpan())
        SameAll(output, row.Expected, "hermite")
    End Sub

    ' The C# class has no measured number with a standard deviation.
    Private Sub NoMeasuredForm()
        Dim flags = BindingFlags.Public Or BindingFlags.Static
        For Each method In GetType(Ode).GetMethods(flags)
            Dim text = method.ToString()
            If text.Contains("Deviation") OrElse text.Contains("StdDev") Then
                Fail("unexpected measured value " & method.Name)
            End If
        Next
    End Sub

    Private Sub PageNames(path As String)
        Dim text = File.ReadAllText(path)
        If text.Contains("<!-- package: in preparation -->", StringComparison.Ordinal) Then
            Fail("page still says in preparation")
        End If

        Dim names As New HashSet(Of String)()
        Dim flags = BindingFlags.Public Or BindingFlags.Static
        For Each method In GetType(Ode).GetMethods(flags)
            names.Add(method.Name)
        Next
        For Each method In GetType(OdeSimple).GetMethods(flags)
            names.Add(method.Name)
        Next

        Dim inFunctions = False
        Dim seen = 0
        For Each line In File.ReadAllLines(path)
            If line.StartsWith("## ", StringComparison.Ordinal) Then
                inFunctions = line.StartsWith("## Functions", StringComparison.Ordinal)
            End If
            If Not inFunctions OrElse Not line.StartsWith("### ", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim name = line.Substring(4).Trim()
            seen += 1
            If Not names.Contains(name) Then
                Fail("no method " & name)
            End If
        Next
        If seen = 0 Then
            Fail("the page has no function heading")
        End If
    End Sub
End Module
