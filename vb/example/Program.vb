Imports System.Globalization
Imports RiceMath.Ode

Module Example
    Sub Main()
        Dim y() As Double = {1.0}
        Dim options As Options = Ode.DefaultOptions()
        Dim stats As Stats = OdeSimple.Solve(Method.Dopri5, Sub(t As Double, s As Double(), rate As Double())
                                                                  rate(0) = -s(0)
                                                              End Sub, 0.0, 1.0, y, options)
        Console.WriteLine(String.Format(CultureInfo.InvariantCulture, "y(1) = {0:F3}, accepted steps {1}", y(0), stats.Accepted))
    End Sub
End Module
