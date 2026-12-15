--  Acceptance checks for the shared reader and the retained libm ports.

package Fixture_Checks
  with SPARK_Mode => Off  --  Test float arithmetic and bit conversions.
is
   procedure Control;
   procedure Tables;
   procedure Bits;
   procedure Edges;
end Fixture_Checks;
