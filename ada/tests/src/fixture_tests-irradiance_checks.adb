with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Characters.Handling;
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
      function R (V : Long_Float) return Real
      is (Real (V));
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
      function Pick (R : D.Components_Result; Field : String) return Result
      is (if not R.Ok
          then (False, R.Failure)
          else
            (True,
             (if Field = "ghi"
              then R.Value.Ghi
              elsif Field = "dni"
              then R.Value.Dni
              else R.Value.Dhi)));
      function Convert (R : C.Components_Result) return D.Components_Result
      is (if R.Ok
          then (True, (R.Value.Ghi, R.Value.Dni, R.Value.Dhi))
          else (False, R.Failure));
      function Convert (R : C.Result) return Result
      is (if R.Ok then (True, R.Value) else (False, R.Failure));
      function Eval
        (N : Model; V, W, X, Y, Z : Real; Field : String) return Result
      is (case N is
            when Haurwitz_Ghi                     =>
              Convert (C.Haurwitz_Ghi (V)),
            when Ineichen_Perez                   =>
              Pick (Convert (C.Ineichen_Perez (V, W, X, Y, Z)), Field),
            when Clearness_Index                  =>
              D.Clearness_Index (V, W, X),
            when Erbs_Diffuse_Fraction            =>
              D.Erbs_Diffuse_Fraction (V),
            when Boland_Diffuse_Fraction          =>
              D.Boland_Diffuse_Fraction (V, W, X),
            when Orgill_Hollands_Diffuse_Fraction =>
              D.Orgill_Hollands_Diffuse_Fraction (V),
            when Closure_Dni                      => D.Closure_Dni (V, W, X),
            when Closure_Ghi                      => D.Closure_Ghi (V, W, X),
            when Closure_Dhi                      => D.Closure_Dhi (V, W, X),
            when Clearsky_Index                   =>
              D.Clearsky_Index (V, W, X),
            when Erbs                             =>
              Pick (D.Erbs (V, W, X), Field),
            when Boland                           =>
              Pick (D.Boland (V, W, X, Y, Z), Field),
            when Orgill_Hollands                  =>
              Pick (D.Orgill_Hollands (V, W, X), Field));
      function Tag (R : Result) return String
      is (if R.Ok
          then "-"
          elsif R.Failure.Kind = No_Value
          then "NoValue"
          else "InvalidInput:" & Texts.To_String (R.Failure.Name));
      function Tag (R : D.Components_Result) return String
      is (Tag (Pick (R, "ghi")));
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
               R :=
                 Eval
                   (N,
                    A (1),
                    A (2),
                    A (3),
                    A (4),
                    A (5),
                    (if Main then Field (2) else "-"));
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
         Input, Output : Ada.Text_IO.File_Type;
         Temp          : constant String := "../target/ada/closure.tsv";
      begin
         Ada.Text_IO.Open (Input, Ada.Text_IO.In_File, Path);
         Ada.Text_IO.Create (Output, Ada.Text_IO.Out_File, Temp);
         Ada.Text_IO.Put_Line
           (Output, "function" & String'([1 .. 8 => ASCII.HT]));
         while not Ada.Text_IO.End_Of_File (Input) loop
            Ada.Text_IO.Put_Line (Output, Ada.Text_IO.Get_Line (Input));
         end loop;
         Ada.Text_IO.Close (Input);
         Ada.Text_IO.Close (Output);
         Assert (Replay (Temp).Ok, "closure replay");
      end Replay_Closure;
      procedure Must (Condition : Boolean);
      procedure Must (Condition : Boolean) is
      begin
         Assert (Condition, "irradiance property");
      end Must;
      procedure Fractions;
      procedure Fractions is
         Previous   : Real := Real'Last;
         K, F, B, O : Real;
      begin
         for I in 0 .. 100 loop
            K := Real (I) / 100.0;
            F := D.Erbs_Diffuse_Fraction (K).Value;
            B :=
              D.Boland_Diffuse_Fraction (K, R (6.63), R (5.38 / 6.63)).Value;
            O := D.Orgill_Hollands_Diffuse_Fraction (K).Value;
            Must (F >= R (0.1645) and F <= 1.0);
            Must (B >= 0.0 and B <= Previous and O >= 0.0 and O <= 1.0);
            Previous := B;
         end loop;
      end Fractions;
      procedure Properties;
      procedure Properties is
         Previous : Real := Real'Last;
         P        : D.Components_Result;
         Q        : C.Components_Result;
         Z, F, Am : Real;
         Rad      : constant Real := R (0.017453292519943295);
      begin
         for I in 0 .. 89 loop
            Z := Real (I);
            F := C.Haurwitz_Ghi (Z).Value;
            Must (F < Previous);
            Previous := F;
            if I <= 85 then
               Am :=
                 1.0
                 / (Cos (Z * Rad)
                    + R (0.50572) * (R (96.07995) - Z)**R (-1.6364));
               Q := C.Ineichen_Perez (Z, Am, 3.0, 0.0, 1361.0);
               Must
                 (Q.Ok
                  and then Q.Value.Dni >= 0.0
                  and then Q.Value.Dhi >= 0.0);
               Must
                 (abs (Q.Value.Dni * Cos (Z * Rad) + Q.Value.Dhi - Q.Value.Ghi)
                  <= 32.0 * Real'Model_Epsilon * Q.Value.Ghi);
               Must
                 (abs (D.Closure_Dni
                         (D.Closure_Ghi (400.0, 100.0, Z).Value, 100.0, Z)
                         .Value
                       - 400.0)
                  <= 32.0 * Real'Model_Epsilon * 400.0);
               P := D.Erbs (500.0, Z, 1361.0);
               Must
                 (P.Value.Ghi = 500.0
                  and then abs (D.Closure_Ghi (P.Value.Dni, P.Value.Dhi, Z)
                                  .Value
                                - 500.0)
                           <= 32.0 * Real'Model_Epsilon * 500.0);
            end if;
         end loop;
         Previous := Real'Last;
         for I in 2 .. 5 loop
            Q := C.Ineichen_Perez (30.0, 1.2, Real (I), 0.0, 1361.0);
            Must (Q.Value.Ghi < Previous);
            Previous := Q.Value.Ghi;
         end loop;
         for I in 87 .. 180 loop
            P := D.Erbs (500.0, Real (I), 1361.0);
            Must (P.Value.Dni = 0.0 and P.Value.Dhi = 500.0);
            if I >= 90 then
               Q := C.Ineichen_Perez (Real (I), 1.0, 3.0, 0.0, 1361.0);
               Must
                 (Q.Value.Ghi = 0.0
                  and Q.Value.Dni = 0.0
                  and Q.Value.Dhi = 0.0
                  and C.Haurwitz_Ghi (Real (I)).Value = 0.0);
            end if;
         end loop;
      end Properties;
      procedure Edges;
      procedure Edges is
         A : Args := [-1.0, 181.0, 0.0, 0.0, 0.0];
      begin
         Must
           (Tag (Eval (Erbs, A (1), A (2), A (3), A (4), A (5), "ghi"))
            = "InvalidInput:ghi");
         for Z of Args'([30.0, 100.0, 90.0, 180.0, 0.0]) loop
            Must
              (Tag (Convert (C.Ineichen_Perez (Z, 0.0, 0.5, -1001.0, 0.0)))
               = "InvalidInput:air_mass");
            Must
              (Tag (Convert (C.Ineichen_Perez (Z, 1.0, 0.5, -1001.0, 0.0)))
               = "InvalidInput:linke_turbidity");
            Must
              (Tag (Convert (C.Ineichen_Perez (Z, 1.0, 3.0, -1001.0, 0.0)))
               = "InvalidInput:altitude");
            Must
              (Tag (Convert (C.Ineichen_Perez (Z, 1.0, 3.0, 0.0, 0.0)))
               = "InvalidInput:dni_extra");
            Must
              (Tag (D.Clearness_Index (0.0, 181.0, 0.0))
               = "InvalidInput:zenith");
            Must
              (Tag (Pick (D.Erbs (500.0, Z, 0.0), "ghi"))
               = "InvalidInput:dni_extra");
         end loop;
         Must (D.Erbs_Diffuse_Fraction (0.0).Value = 1.0);
         Must (D.Erbs_Diffuse_Fraction (1.0).Value = R (0.165));
         Must (D.Erbs_Diffuse_Fraction (R (0.79223)).Value < R (0.165));
         Must
           (D.Clearsky_Index (Real'Last, Real'Model_Small, 1.0).Value = 1.0);
         Must (Tag (D.Closure_Ghi (Real'Last, Real'Last, 0.0)) = "NoValue");
         Must (Tag (D.Closure_Dni (Real'Last, 0.0, 89.9)) = "NoValue");
         Must (D.Closure_Dni (1.0, 1.0, 89.9).Value = 0.0);
         Must (D.Boland_Diffuse_Fraction (1.0, Real'Last, -1.0).Value = 0.0);
         Must
           (D.Erbs_Diffuse_Fraction (R (0.22)).Value
            = 1.0 - R (0.09) * R (0.22));
         Must (D.Erbs_Diffuse_Fraction (R (0.8)).Value > R (0.165));
         A := [100.0, 0.0, 0.5, -1001.0, 0.0];
         Must
           (Tag
              (Eval (Ineichen_Perez, A (1), A (2), A (3), A (4), A (5), "ghi"))
            = "InvalidInput:air_mass");
      end Edges;
      --  Given extreme valid inputs, when arithmetic makes NaN before a
      --  clamp, then Rust's min semantics still give the finite cap.
      procedure Clamp_Edges;
      procedure Clamp_Edges is
         P : constant D.Components_Result := D.Erbs (0.0, 45.0, 1361.0);
         K : Real;
      begin
         Must (P.Value.Ghi = 0.0 and P.Value.Dni = 0.0 and P.Value.Dhi = 0.0);
         for Z of Args'([0.0, 45.0, 87.0, 90.0, 180.0]) loop
            for G of Args'([0.0, 50.0, 500.0, 2000.0, Real'Last]) loop
               K := D.Clearness_Index (G, Z, 1361.0).Value;
               Must (K >= 0.0 and K <= 1.0);
            end loop;
         end loop;
         Must
           (abs (D.Clearness_Index (50.0, 90.0, 1361.0).Value
                 - 50.0 / (1361.0 * R (0.065)))
            <= Real'Model_Epsilon);
         Must (D.Clearness_Index (2000.0, 0.0, 1361.0).Value = 1.0);
         Must (D.Clearness_Index (0.0, 90.0, Real'Succ (0.0)).Value = 1.0);
         Must
           (D.Clearness_Index (Real'Last, 0.0, Real'Succ (0.0)).Value = 1.0);
      end Clamp_Edges;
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
         Clamp_Edges;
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
      P : C32.Components_Result;
      Q : C64.Components_Result;
      U : D32.Components_Result;
      V : D64.Components_Result;
      procedure Close
        (A         : Float;
         B         : Long_Float;
         Tolerance : Long_Float := 512.0 * Long_Float (Float'Model_Epsilon));
      procedure Close
        (A         : Float;
         B         : Long_Float;
         Tolerance : Long_Float := 512.0 * Long_Float (Float'Model_Epsilon)) is
      begin
         Assert
           (abs (Long_Float (A) - B)
            <= Tolerance * Long_Float'Max (abs B, 1.0),
            "f32 agrees with f64");
      end Close;
   begin
      for Z in 0 .. 90 loop
         Close
           (C32.Haurwitz_Ghi (Float (Z)).Value,
            C64.Haurwitz_Ghi (Long_Float (Z)).Value,
            1.0E-5);
         P := C32.Ineichen_Perez (Float (Z), 1.2, 3.0, 0.0, 1361.0);
         Q :=
           C64.Ineichen_Perez
             (Long_Float (Z), Long_Float (Float'(1.2)), 3.0, 0.0, 1361.0);
         Close (P.Value.Ghi, Q.Value.Ghi, 1.0E-5);
         Close (P.Value.Dni, Q.Value.Dni, 1.0E-5);
         Close (P.Value.Dhi, Q.Value.Dhi, 1.0E-5);
         Close
           (D32.Clearness_Index (500.0, Float (Z), 1361.0).Value,
            D64.Clearness_Index (500.0, Long_Float (Z), 1361.0).Value,
            8.0 * Long_Float (Float'Model_Epsilon));
         Close
           (D32.Erbs_Diffuse_Fraction
              (D32.Clearness_Index (500.0, Float (Z), 1361.0).Value)
              .Value,
            D64.Erbs_Diffuse_Fraction
              (D64.Clearness_Index (500.0, Long_Float (Z), 1361.0).Value)
              .Value,
            64.0 * Long_Float (Float'Model_Epsilon));
         U := D32.Erbs (500.0, Float (Z), 1361.0);
         V := D64.Erbs (500.0, Long_Float (Z), 1361.0);
         Close (U.Value.Ghi, V.Value.Ghi);
         Close (U.Value.Dni, V.Value.Dni);
         Close (U.Value.Dhi, V.Value.Dhi);
      end loop;
      F32.Check;
      F64.Check;
   end Run;
end Irradiance_Checks;
