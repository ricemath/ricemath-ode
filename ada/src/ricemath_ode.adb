with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Ricemath_Ode
  with SPARK_Mode => On
is

   package body Generic_Types
     with SPARK_Mode => Off
   is

      package Real_IO is new Ada.Text_IO.Float_IO (Real);

      function Plain (D : String; E : Integer) return String;
      function Positive_Image (V : Real) return String;

      function Int_Image (N : Integer) return String
      is (Ada.Strings.Fixed.Trim (Integer'Image (N), Ada.Strings.Left));

      function Zeros (N : Natural) return String
      is (Ada.Strings.Fixed."*" (N, '0'));

      --  Writes the plain decimal text of digits D and decimal exponent E.
      --  The value is D(1).D(2 ..) * 10 ** E, and D has no trailing zero.
      function Plain (D : String; E : Integer) return String is
      begin
         if E < 0 then
            return "0." & Zeros (-E - 1) & D;
         elsif D'Length <= E + 1 then
            return D & Zeros (E + 1 - D'Length);
         else
            return
              D (D'First .. D'First + E) & "." & D (D'First + E + 1 .. D'Last);
         end if;
      end Plain;

      --  Gives the shortest digits that read back as the same value.
      function Positive_Image (V : Real) return String is
         Buf : String (1 .. 64);
      begin
         for Digits_Count in 1 .. Real'Digits + 3 loop
            Real_IO.Put
              (To   => Buf,
               Item => V,
               Aft  => Integer'Max (1, Digits_Count - 1),
               Exp  => 2);
            declare
               Text : constant String :=
                 Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both);
               Mark : constant Natural := Ada.Strings.Fixed.Index (Text, "E");
            begin
               if Real'Value (Text) = V or else Digits_Count = Real'Digits + 3
               then
                  declare
                     Mantissa : constant String :=
                       Text (Text'First .. Text'First)
                       & Text (Text'First + 2 .. Mark - 1);
                     Last     : Natural := Mantissa'Last;
                  begin
                     while Last > Mantissa'First and then Mantissa (Last) = '0'
                     loop
                        Last := Last - 1;
                     end loop;
                     return
                       Plain
                         (Mantissa (Mantissa'First .. Last),
                          Integer'Value (Text (Mark + 1 .. Text'Last)));
                  end;
               end if;
            end;
         end loop;
         return "";
      end Positive_Image;

      function Number_Image (V : Real) return String is
      begin
         if V /= V then
            return "NaN";
         elsif V > Real'Last then
            return "inf";
         elsif V < -Real'Last then
            return "-inf";
         elsif V = 0.0 then
            return (if Real'Copy_Sign (1.0, V) < 0.0 then "-0" else "0");
         elsif V < 0.0 then
            return "-" & Positive_Image (-V);
         else
            return Positive_Image (V);
         end if;
      end Number_Image;

      function Message (E : Error) return String is
      begin
         case E.Kind is
            when Invalid_Input       =>
               return
                 "invalid input "
                 & To_String (E.Name)
                 & ": "
                 & To_String (E.Reason);

            when Step_Size_Too_Small =>
               return
                 "step size "
                 & Number_Image (E.H)
                 & " too small at t = "
                 & Number_Image (E.T);

            when Too_Many_Steps      =>
               return "too many steps, stopped at t = " & Number_Image (E.T);

            when Non_Finite_Value    =>
               return "non-finite value of f at t = " & Number_Image (E.T);

            when Singular_Matrix     =>
               return "singular matrix at column " & Int_Image (E.Column);
         end case;
      end Message;

      function Default_Options return Options
      is (RTol               => Real (Default_RTol_C64),
          ATol               => Real (Default_ATol_C64),
          First_Step         => 0.0,
          Max_Step           => Real'Last,
          Unbounded_Max_Step => True,
          Max_Steps          => Default_Max_Steps);

   end Generic_Types;

end Ricemath_Ode;
