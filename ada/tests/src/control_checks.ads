--  Replay and properties for the control and Hermite packages.

package Control_Checks
  with SPARK_Mode => Off  --  Tests use float arithmetic.
is
   procedure Replay;
   procedure Properties;
end Control_Checks;
