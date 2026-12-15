with Ada.Containers;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Ode.Libm;

package body Fixture_Checks
  with SPARK_Mode => Off  --  Test float arithmetic and bit conversions.
is
   use AUnit.Assertions;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;

   function From64 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function From32 is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
   function To32 is new
     Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);

   --  Given each shared table, when read, then counts match TestFixtureTables
   --  in go/ode_test.go and column lookup preserves the header order.
   procedure Tables is
      T64 : constant Table := Read ("tests/fixtures/cases.tsv");
      T32 : constant Table := Read ("tests/fixtures/cases_f32.tsv");
   begin
      Assert (T64.Rows.Length = 1559, "f64 row count");
      Assert (T32.Rows.Length = 1503, "f32 row count");
      for I in T64.Columns.First_Index .. T64.Columns.Last_Index loop
         Assert (Column (T64, T64.Columns.Element (I)) = I, "column f64");
         Assert (Column (T32, T64.Columns.Element (I)) = I, "column f32");
      end loop;
   end Tables;

   --  Given Rust vectors, when exp or scalbn runs, then both types match bits.
   procedure Bits is
      T : constant Table := Read ("ada/tests/data/libm_bits.tsv");
   begin
      Assert (T.Rows.Length = 4220, "all Rust vectors present");
      for Row of T.Rows loop
         declare
            Input  : constant String := Row.Element (2);
            Output : constant String := Row.Element (3);
            Name   : constant String := Row.Element (1);
            N      : constant Integer := Integer'Value (Row.Element (4));
         begin
            if Name = "exp" or else Name = "scalbn" then
               declare
                  X   : constant Long_Float :=
                    From64
                      (Interfaces.Unsigned_64'Value ("16#" & Input & "#"));
                  Y   : constant Long_Float :=
                    From64
                      (Interfaces.Unsigned_64'Value ("16#" & Output & "#"));
                  Got : constant Long_Float :=
                    (if Name = "exp"
                     then Ricemath_Ode.Libm.Exp (X)
                     else Ricemath_Ode.Libm.Scalbn (X, N));
               begin
                  Assert (Same_Bits (Got, Y), Name & " " & Input & N'Image);
               end;
            else
               Assert
                 (Name = "expf" or else Name = "scalbnf", "known function");
               declare
                  X   : constant Float :=
                    From32
                      (Interfaces.Unsigned_32'Value ("16#" & Input & "#"));
                  Y   : constant Float :=
                    From32
                      (Interfaces.Unsigned_32'Value ("16#" & Output & "#"));
                  Got : constant Float :=
                    (if Name = "expf"
                     then Ricemath_Ode.Libm.Exp (X)
                     else Ricemath_Ode.Libm.Scalbn (X, N));
               begin
                  Assert
                    ((Got /= Got and then Y /= Y)
                     or else To32 (Got) = To32 (Y),
                     Name & " " & Input & N'Image);
               end;
            end if;
         end;
      end loop;
   end Bits;

   --  Given malformed fields, when read, then errors identify the row.
   procedure Edges is
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad-row.tsv";
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "x" & ASCII.HT);
      Ada.Text_IO.Close (File);
      declare
         T : constant Table := Read (Path);
      begin
         Assert (T.Rows.Element (1).Element (2) = "", "empty last field");
      end;
      Ada.Text_IO.Open (File, Ada.Text_IO.Append_File, Path);
      Ada.Text_IO.Put_Line (File, "wrong");
      Ada.Text_IO.Close (File);
      begin
         declare
            T : constant Table := Read (Path);
         begin
            Assert (T.Rows.Is_Empty, "bad row accepted");
         end;
         Assert (False, "bad row must raise");
      exception
         when E : Bad_Row =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), Path & ":4:")
               = 1,
               "error names line 4");
      end;
      Assert (Same_Bits (Number ("nan"), Number ("-")), "NaN fields");
      Assert (Number ("inf") > Long_Float'Last, "positive infinity");
      Assert (Number ("-inf") < -Long_Float'Last, "negative infinity");
      Assert (Number ("1.25") = 1.25, "finite field");
      Assert (not Same_Bits (0.0, -0.0), "signed zero bits");
      Assert (Within (1.25, 1.0, 0.125, 1.0, 2.0), "bound included");
      Assert (not Within (1.5, 1.0, 0.125, 1.0, 2.0), "outside bound");
      begin
         Assert (Number ("") = 0.0, "empty field accepted");
         Assert (False, "empty field must raise");
      exception
         when Bad_Row =>
            null;
      end;
      begin
         Assert (Number ("bad") = 0.0, "invalid field accepted");
         Assert (False, "invalid field must raise");
      exception
         when Bad_Row =>
            null;
      end;
   end Edges;
end Fixture_Checks;
