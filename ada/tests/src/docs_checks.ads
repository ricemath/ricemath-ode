package Docs_Checks
  with SPARK_Mode => Off
is
   --  The example in docs/ada.md equals the example files.
   procedure Example;
   --  Each public subprogram has a section in docs/ada.md.
   procedure Functions;
   --  The example text of docs/ada.md and the first differing line.
   function First_Difference (Left, Right : String) return String;
end Docs_Checks;
