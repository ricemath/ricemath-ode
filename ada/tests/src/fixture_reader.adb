with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader
  with SPARK_Mode => Off  --  Fixture float arithmetic and bit conversions.
is
   use type Ada.Containers.Count_Type;
   use type Interfaces.Unsigned_64;

   function Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Split (Line : String) return Field_Vectors.Vector;
   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               if Result.Columns.Is_Empty then
                  Result.Columns := Split (Line);
               else
                  declare
                     Fields : constant Field_Vectors.Vector := Split (Line);
                  begin
                     if Fields.Length /= Result.Columns.Length then
                        Ada.Text_IO.Close (File);
                        raise Bad_Row
                          with
                            Path
                            & ":"
                            & Ada.Strings.Fixed.Trim
                                (Natural'Image (Number), Ada.Strings.Left)
                            & ": bad row, wrong number of fields";
                     end if;
                     Result.Rows.Append (Fields);
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Column (T : Table; Name : String) return Positive is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns.Element (I) = Name then
            return I;
         end if;
      end loop;
      raise Bad_Row with "no column " & Name;
   end Column;

   function Number (Field : String) return Long_Float is
   begin
      if Field = "-" or else Field = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Field = "inf" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Field = "-inf" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      elsif Field'Length = 0 then
         raise Bad_Row with "empty number field";
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Bad_Row with "bad number " & Field;
   end Number;

   function Same_Bits (Got, Want : Long_Float) return Boolean is
   begin
      if Got /= Got and then Want /= Want then
         return True;
      end if;
      return Bits (Got) = Bits (Want);
   end Same_Bits;
end Fixture_Reader;
