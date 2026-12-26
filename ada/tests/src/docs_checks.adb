with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Example_Run;

package body Docs_Checks
  with SPARK_Mode => Off
is
   use Ada.Strings.Unbounded;
   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Read_File (Path : String) return String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Result);
   end Read_File;

   --  The lines of the fenced block that follows Marker in Text.
   function Block (Text, Marker : String) return String is
      Start : constant Natural := Ada.Strings.Fixed.Index (Text, Marker);
      Open  : Natural;
      Body_Start : Natural;
      Close : Natural;
   begin
      AUnit.Assertions.Assert (Start > 0, "docs/ada.md lacks " & Marker);
      Open := Ada.Strings.Fixed.Index (Text, "```", Start);
      Body_Start := Ada.Strings.Fixed.Index (Text, "" & LF, Open) + 1;
      Close := Ada.Strings.Fixed.Index (Text, "```", Body_Start);
      return Text (Body_Start .. Close - 1);
   end Block;

   function First_Difference (Left, Right : String) return String is
      L : Natural := Left'First;
      R : Natural := Right'First;
      N : Natural := 1;
   begin
      while L <= Left'Last and then R <= Right'Last loop
         declare
            LE : constant Natural :=
              Ada.Strings.Fixed.Index (Left (L .. Left'Last), "" & LF);
            RE : constant Natural :=
              Ada.Strings.Fixed.Index (Right (R .. Right'Last), "" & LF);
            LL : constant Natural := (if LE = 0 then Left'Last else LE - 1);
            RL : constant Natural := (if RE = 0 then Right'Last else RE - 1);
         begin
            if Left (L .. LL) /= Right (R .. RL) then
               return "line" & N'Image & ": " & Right (R .. RL);
            end if;
            L := LL + 2;
            R := RL + 2;
            N := N + 1;
         end;
      end loop;
      return (if L > Left'Last and then R > Right'Last then ""
              else "line" & N'Image & ": length differs");
   end First_Difference;

   procedure Same (Name, Doc, Real : String) is
      Diff : constant String := First_Difference (Real, Doc);
   begin
      AUnit.Assertions.Assert (Diff = "", Name & " differs at " & Diff);
   end Same;

   procedure Example is
      Page : constant String := Read_File ("docs/ada.md");
   begin
      Same
        ("example code",
         Block (Page, "<!-- code of ada/examples/example_run.adb -->"),
         Read_File ("ada/examples/example_run.adb"));
      Same
        ("example output",
         Block (Page, "<!-- expected output of ada/examples/example.adb -->"),
         Example_Run.Text);
   end Example;

   procedure Functions is
      Page  : constant String := Read_File ("docs/ada.md");
      Names : constant array (Positive range <>) of access constant String :=
        [new String'("Validate_Options"), new String'("Error_Norm"),
         new String'("Initial_Step"), new String'("Step"),
         new String'("Work_Len"), new String'("Solve"),
         new String'("Solve_With"), new String'("Solve_Dense"),
         new String'("Solve_Integral"), new String'("Solve_Event"),
         new String'("Solve_Event_Dir"), new String'("Solve_Fixed"),
         new String'("Richardson_Work_Len"),
         new String'("Solve_Fixed_Richardson"), new String'("Hermite"),
         new String'("Lu_Factor"), new String'("Lu_Solve"),
         new String'("Lu_Det"), new String'("Matrix_Norm1"),
         new String'("Rosenbrock23_Work_Len"),
         new String'("Rosenbrock23_Fd_Work_Len"),
         new String'("Rosenbrock23_Step"),
         new String'("Radau5_Work_Len"), new String'("Radau5_Fd_Work_Len"),
         new String'("Radau5_Interp"), new String'("Bdf_Work_Len"),
         new String'("Bdf_Fd_Work_Len"), new String'("Bdf_Band_Work_Len"),
         new String'("Bdf_Interp"), new String'("Bdf_Fixed"),
         new String'("Dae_Work_Len"), new String'("Dae_Fd_Work_Len"),
         new String'("Dae_Band_Work_Len"),
         new String'("Dae_Consistent_Start_Work_Len"),
         new String'("Dae_Consistent_Start_Fd_Work_Len"),
         new String'("Lu_Solve_Transpose"), new String'("Lu_Rcond1"),
         new String'("Fd_Jacobian"), new String'("Band_Len"),
         new String'("Band_Lu_Factor"),
         new String'("Band_Lu_Solve"), new String'("Band_Lu_Det")];
   begin
      for Name of Names loop
         AUnit.Assertions.Assert
           (Ada.Strings.Fixed.Index (Page, "### " & Name.all & LF) > 0,
            "docs/ada.md has no section for " & Name.all);
      end loop;
   end Functions;
end Docs_Checks;
