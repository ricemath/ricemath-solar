with Ada.Characters.Handling;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Solar.Clearsky;
with Ricemath_Solar.Decomposition;

separate (Fixture_Tests)
package body Irradiance_Checks is
   pragma Suppress (Validity_Check); --  Test IEEE nonfinite inputs.
   pragma Suppress (Range_Check); --  Test IEEE overflow results.
   use Ricemath_Solar;
   generic
      type Real is digits <>;
   package Precision_Checks is
      procedure Check;
   end Precision_Checks;
   package body Precision_Checks is
      package C is new Clearsky.Generic_Models (Real);
      package D is new Decomposition.Generic_Models (Real);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use Math;
      subtype Result is D.Result;
      type Model is
        (Haurwitz_Ghi,
         Ineichen_Perez,
         Clearness_Index,
         Erbs_Diffuse_Fraction,
         Erbs,
         Boland_Diffuse_Fraction,
         Boland,
         Orgill_Hollands_Diffuse_Fraction,
         Orgill_Hollands,
         Closure_Dni,
         Closure_Ghi,
         Closure_Dhi,
         Clearsky_Index);
      type Args is array (1 .. 5) of Real;
      type Counts is array (Model) of Natural;
      Rows, Errors : Counts := [others => 0];
      function Eval (N : Model; A : Args; Field : String) return Result;
      function Eval (N : Model; A : Args; Field : String) return Result is
         P : D.Components_Result;
      begin
         case N is
            when Haurwitz_Ghi                     =>
               declare
                  R : constant C.Result := C.Haurwitz_Ghi (A (1));
               begin
                  return
                    (if R.Ok then (True, R.Value) else (False, R.Failure));
               end;

            when Ineichen_Perez                   =>
               declare
                  R : constant C.Components_Result :=
                    C.Ineichen_Perez (A (1), A (2), A (3), A (4), A (5));
               begin
                  if not R.Ok then
                     return (False, R.Failure);
                  end if;
                  return
                    (True,
                     (if Field = "ghi"
                      then R.Value.Ghi
                      elsif Field = "dni"
                      then R.Value.Dni
                      else R.Value.Dhi));
               end;

            when Clearness_Index                  =>
               return D.Clearness_Index (A (1), A (2), A (3));

            when Erbs_Diffuse_Fraction            =>
               return D.Erbs_Diffuse_Fraction (A (1));

            when Boland_Diffuse_Fraction          =>
               return D.Boland_Diffuse_Fraction (A (1), A (2), A (3));

            when Orgill_Hollands_Diffuse_Fraction =>
               return D.Orgill_Hollands_Diffuse_Fraction (A (1));

            when Closure_Dni                      =>
               return D.Closure_Dni (A (1), A (2), A (3));

            when Closure_Ghi                      =>
               return D.Closure_Ghi (A (1), A (2), A (3));

            when Closure_Dhi                      =>
               return D.Closure_Dhi (A (1), A (2), A (3));

            when Clearsky_Index                   =>
               return D.Clearsky_Index (A (1), A (2), A (3));

            when Erbs                             =>
               P := D.Erbs (A (1), A (2), A (3));

            when Boland                           =>
               P := D.Boland (A (1), A (2), A (3), A (4), A (5));

            when Orgill_Hollands                  =>
               P := D.Orgill_Hollands (A (1), A (2), A (3));
         end case;
         return
           (if not P.Ok
            then (False, P.Failure)
            else
              (True,
               (if Field = "ghi"
                then P.Value.Ghi
                elsif Field = "dni"
                then P.Value.Dni
                else P.Value.Dhi)));
      end Eval;
      function Tag (R : Result) return String
      is (if R.Ok
          then "-"
          elsif R.Failure.Kind = No_Value
          then "NoValue"
          else "InvalidInput:" & Texts.To_String (R.Failure.Name));
      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive);
      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive) is
         Main        : constant Boolean := Cols > 9;
         Offset      : constant Positive := (if Main then 2 else 1);
         E           : constant Positive := (if Main then 13 else 5);
         Scale       : constant Positive := (if Main then 16 else 7);
         function Field (I : Positive) return String
         is (Line (F (I).First .. F (I).Last));
         function Number (I : Positive) return Long_Float;
         function Number (I : Positive) return Long_Float is
            V : Long_Float;
         begin
            Assert (Parse (Field (I), V), "bad number" & Num'Image);
            return V;
         end Number;
         A           : Args := [others => 0.0];
         R           : Result;
         Y, O, Bound : Long_Float;
         Context     : constant String := Field (1) & Num'Image;
      begin
         for N in Model loop
            if Ada.Characters.Handling.To_Lower (N'Image) = Field (1) then
               for I in 1 .. (if Main then 5 else 3) loop
                  if Field (I + Offset) /= "-" then
                     A (I) := Real (Number (I + Offset));
                  end if;
               end loop;
               R := Eval (N, A, (if Main then Field (2) else "-"));
               Rows (N) := Rows (N) + 1;
               Assert (Tag (R) = Field (E), Context & " error " & Tag (R));
               if not R.Ok then
                  Errors (N) := Errors (N) + 1;
               else
                  Y := Long_Float (R.Value);
                  O := Number (E + 1);
                  Bound :=
                    Number (Scale + 1)
                    * Long_Float (Real'Model_Epsilon)
                    * Number (Scale);
                  Assert (abs (Y - O) <= Bound, Context & " route O");
                  if Field (Scale + 2) /= "-" then
                     Assert
                       (abs (Y - Number (Scale + 2))
                        <= Bound + abs (Number (Scale + 2) - O),
                        Context & " route X");
                  end if;
               end if;
            end if;
         end loop;
      end Row;
      function Replay is new Read (Row);
      procedure Replay_Closure (Path : String);
      procedure Replay_Closure (Path : String) is
         File : Ada.Text_IO.File_Type;
         Num  : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line  : constant String := Ada.Text_IO.Get_Line (File);
               F     : Field_Array;
               Start : Positive := Line'First;
               Cols  : Natural := 0;
            begin
               Num := Num + 1;
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  for I in Line'First .. Line'Last + 1 loop
                     if I > Line'Last or else Line (I) = ASCII.HT then
                        Cols := Cols + 1;
                        Assert (Cols <= F'Last, "closure column count");
                        F (Cols) := (Start, I - 1);
                        Start := I + 1;
                     end if;
                  end loop;
                  Assert (Cols = 9, "closure columns");
                  Row (Line, F, Cols, Num);
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
      end Replay_Closure;
      procedure Fractions;
      procedure Fractions is
         Previous   : Real := Real'Last;
         K, F, B, O : Real;
      begin
         for I in 0 .. 100 loop
            K := Real (I) / 100.0;
            F := D.Erbs_Diffuse_Fraction (K).Value;
            B :=
              D.Boland_Diffuse_Fraction
                (K, Real (Long_Float'(6.63)), Real (Long_Float'(5.38 / 6.63)))
                .Value;
            O := D.Orgill_Hollands_Diffuse_Fraction (K).Value;
            Assert
              (F >= Real (Long_Float'(0.1645)) and F <= 1.0,
               "Erbs fraction bounds");
            Assert
              (B >= 0.0 and B <= Previous and O >= 0.0 and O <= 1.0,
               "other fractions");
            Previous := B;
         end loop;
      end Fractions;
      procedure Properties;
      procedure Properties is
         Previous : Real := Real'Last;
         P        : D.Components_Result;
         Q        : C.Components_Result;
         Z, F, Am : Real;
         Rad      : constant Real := Real (Long_Float'(0.017453292519943295));
      begin
         for I in 0 .. 89 loop
            Z := Real (I);
            F := C.Haurwitz_Ghi (Z).Value;
            Assert (F < Previous, "Haurwitz zenith monotonicity");
            Previous := F;
            if I <= 85 then
               Am :=
                 1.0
                 / (Math.Cos (Z * Rad)
                    + Real (Long_Float'(0.50572))
                      * (Real (Long_Float'(96.07995)) - Z)
                        **Real (Long_Float'(-1.6364)));
               Q := C.Ineichen_Perez (Z, Am, 3.0, 0.0, 1361.0);
               Assert
                 (Q.Ok and then Q.Value.Dni >= 0.0 and then Q.Value.Dhi >= 0.0,
                  "clear sky components");
               Assert
                 (abs (Q.Value.Dni
                       * Math.Cos (Z * Rad)
                       + Q.Value.Dhi
                       - Q.Value.Ghi)
                  <= 32.0 * Real'Model_Epsilon * Q.Value.Ghi,
                  "clear sky conservation");
               Assert
                 (abs (D.Closure_Dni
                         (D.Closure_Ghi (400.0, 100.0, Z).Value, 100.0, Z)
                         .Value
                       - 400.0)
                  <= 32.0 * Real'Model_Epsilon * 400.0,
                  "closure round trip");
               P := D.Erbs (500.0, Z, 1361.0);
               Assert
                 (P.Value.Ghi = 500.0
                  and then abs (D.Closure_Ghi (P.Value.Dni, P.Value.Dhi, Z)
                                  .Value
                                - 500.0)
                           <= 32.0 * Real'Model_Epsilon * 500.0,
                  "Erbs conservation");
            end if;
         end loop;
         Previous := Real'Last;
         for I in 2 .. 5 loop
            Q := C.Ineichen_Perez (30.0, 1.2, Real (I), 0.0, 1361.0);
            Assert (Q.Value.Ghi < Previous, "turbidity");
            Previous := Q.Value.Ghi;
         end loop;
         for I in 87 .. 180 loop
            P := D.Erbs (500.0, Real (I), 1361.0);
            Assert (P.Value.Dni = 0.0 and P.Value.Dhi = 500.0, "cutoff");
            if I >= 90 then
               Q := C.Ineichen_Perez (Real (I), 1.0, 3.0, 0.0, 1361.0);
               Assert
                 (Q.Value.Ghi = 0.0
                  and Q.Value.Dni = 0.0
                  and Q.Value.Dhi = 0.0
                  and C.Haurwitz_Ghi (Real (I)).Value = 0.0,
                  "night");
            end if;
         end loop;
      end Properties;
      procedure Edges;
      procedure Edges is
         A : Args := [-1.0, 181.0, 0.0, 0.0, 0.0];
      begin
         for N in Model loop
            Assert (Tag (Eval (N, A, "ghi")) /= "-", "bad inputs");
         end loop;
         Assert (Tag (Eval (Erbs, A, "ghi")) = "InvalidInput:ghi", "order");
         Assert (D.Erbs_Diffuse_Fraction (0.0).Value = 1.0, "zero index");
         Assert (D.Clearness_Index (2000.0, 0.0, 1361.0).Value = 1.0, "cap");
         Assert
           (D.Clearsky_Index (Real'Last, Real'Model_Small, 1.0).Value = 1.0,
            "overflow cap");
         Assert
           (Tag (D.Closure_Ghi (Real'Last, Real'Last, 0.0)) = "NoValue",
            "overflow sum");
         Assert
           (Tag (D.Closure_Dni (Real'Last, 0.0, 89.9)) = "NoValue",
            "overflow quotient");
         Assert (D.Closure_Dni (1.0, 1.0, 89.9).Value = 0.0, "equal inputs");
         Assert
           (D.Boland_Diffuse_Fraction (1.0, Real'Last, -1.0).Value = 0.0,
            "logistic overflow limit");
         Assert
           (D.Erbs_Diffuse_Fraction (Real (Long_Float'(0.22))).Value
            = 1.0 - Real (Long_Float'(0.09)) * Real (Long_Float'(0.22)),
            "Erbs low breakpoint");
         Assert
           (D.Erbs_Diffuse_Fraction (Real (Long_Float'(0.8))).Value
            > Real (Long_Float'(0.165)),
            "Erbs middle breakpoint");
         A := [100.0, 0.0, 0.5, -1001.0, 0.0];
         Assert
           (Tag (Eval (Ineichen_Perez, A, "ghi")) = "InvalidInput:air_mass",
            "night order");
      end Edges;
      procedure Check is
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      begin
         Assert (Replay ("../tests/fixtures/values" & Suffix).Ok, "main");
         Assert
           (Replay ("../tests/data/decomposition_more" & Suffix).Ok, "extra");
         Replay_Closure ("../tests/data/closure" & Suffix);
         Assert
           (Rows (Haurwitz_Ghi .. Erbs) = [19, 272, 82, 15, 92],
            "main row coverage");
         Assert
           (Errors (Haurwitz_Ghi .. Erbs) = [4, 20, 12, 4, 12],
            "main error coverage");
         for N in Boland_Diffuse_Fraction .. Clearsky_Index loop
            Assert (Rows (N) > 0 and Errors (N) > 0, N'Image & " coverage");
         end loop;
         Fractions;
         Properties;
         Edges;
      end Check;
   end Precision_Checks;
   package F32 is new Precision_Checks (Float);
   package F64 is new Precision_Checks (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package C32 is new Clearsky.Generic_Models (Float);
      package C64 is new Clearsky.Generic_Models (Long_Float);
      package D32 is new Decomposition.Generic_Models (Float);
      package D64 is new Decomposition.Generic_Models (Long_Float);
      procedure Close (A : Float; B : Long_Float);
      procedure Close (A : Float; B : Long_Float) is
      begin
         Assert
           (abs (Long_Float (A) - B)
            <= 512.0
               * Long_Float (Float'Model_Epsilon)
               * Long_Float'Max (abs B, 1.0),
            "f32 agrees with f64");
      end Close;
   begin
      for Z in 0 .. 90 loop
         Close
           (C32.Haurwitz_Ghi (Float (Z)).Value,
            C64.Haurwitz_Ghi (Long_Float (Z)).Value);
         Close
           (D32.Clearness_Index (500.0, Float (Z), 1361.0).Value,
            D64.Clearness_Index (500.0, Long_Float (Z), 1361.0).Value);
         Close
           (D32.Erbs (500.0, Float (Z), 1361.0).Value.Dni,
            D64.Erbs (500.0, Long_Float (Z), 1361.0).Value.Dni);
         Close
           (C32.Ineichen_Perez (Float (Z), 1.2, 3.0, 0.0, 1361.0).Value.Ghi,
            C64.Ineichen_Perez
              (Long_Float (Z), Long_Float (Float'(1.2)), 3.0, 0.0, 1361.0)
              .Value
              .Ghi);
      end loop;
      F32.Check;
      F64.Check;
   end Run;
end Irradiance_Checks;
