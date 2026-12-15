--  Test code: reader for the .tsv files of tests/fixtures/ and the compare
--  rules of tests/common/ (equal bits, or a bound in units of u * scale).
with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

package Fixture_Reader
  with SPARK_Mode => Off  --  Fixture float arithmetic and bit conversions.
is
   Bad_Row : exception;
   --  The message names the file and the line: "path:LINE: reason".

   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Split (Line : String) return Field_Vectors.Vector;
   function Read (Path : String) return Table;
   --  Skips lines that start with '#', takes the first other line as the
   --  column names, and checks that each row has as many fields.

   function Column (T : Table; Name : String) return Positive;
   --  Raises Bad_Row when the column does not exist.

   function Number (Field : String) return Long_Float;
   --  "-" and "nan" give NaN, "inf" and "-inf" give the infinities, and an
   --  empty field raises Bad_Row.

   function Same_Bits (Got, Want : Long_Float) return Boolean;
   --  Equal bits; every NaN equals every NaN.

   function Within (Got, Want, Unit, Scale, K : Long_Float) return Boolean
   is (Same_Bits (Got, Want) or else abs (Got - Want) <= K * Unit * Scale);
end Fixture_Reader;
