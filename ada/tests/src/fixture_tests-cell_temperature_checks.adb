with Ada.Characters.Handling;
with Ricemath_Solar.Cell_Temperature;
with Ricemath_Solar.Clearsky;
with Ricemath_Solar.Decomposition;
with Ada.Numerics.Generic_Elementary_Functions;

separate (Fixture_Tests)
package body Cell_Temperature_Checks is
   --  Error cases pass IEEE NaN and infinity to the public checks.
   pragma Suppress (Validity_Check);
   pragma Suppress (Range_Check);
   use Ricemath_Solar;
   type Values is array (1 .. 9) of Long_Float;
   Interval : constant String := "must be finite and in its stated interval";
   generic
      type Real is digits <>;
   package Precision_Checks is
      procedure Check;
      function Sample (Z : Real) return Values;
   end Precision_Checks;
   package body Precision_Checks is
      package M is new Cell_Temperature.Generic_Models (Real);
      package C is new Clearsky.Generic_Models (Real);
      package D is new Decomposition.Generic_Models (Real);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use type D.Types.Components;
      subtype Result is M.Result;
      type Args is array (1 .. 7) of Real;
      type Counts is array (1 .. 23) of Natural;
      Rows, Errors : Counts := [others => 0];
      type Model is
        (Sandia_Module,
         Sandia_Cell,
         Faiman,
         Pvsyst,
         Ross,
         Noct_Simple,
         Generic_Linear,
         Haurwitz_Ghi,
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
         Clearsky_Index,
         Airmass_Kasten1966,
         Disc_Kn,
         Disc);
      type Samples is array (Model) of Args;
      Defaults     : Samples;
      function Convert (V : D.Result) return Result
      is (if V.Ok then (True, V.Value) else (False, V.Failure));
      function Convert (V : C.Result) return Result
      is (if V.Ok then (True, V.Value) else (False, V.Failure));
      generic
         with package Types is new Generic_Types (Real);
      function Pick
        (V : Types.Components_Result; Field : String) return Result;
      function Pick (V : Types.Components_Result; Field : String) return Result
      is (if not V.Ok
          then (False, V.Failure)
          else
            (True,
             (if Field = "dni"
              then V.Value.Dni
              elsif Field = "dhi"
              then V.Value.Dhi
              else V.Value.Ghi)));
      function Pick_C is new Pick (C.Types);
      function Pick_D is new Pick (D.Types);
      function Eval
        (N : Model; A : Args; Field : String := "ghi") return Result
      is (case N is
            when Sandia_Module                    =>
              M.Sandia_Module_Temperature (A (1), A (2), A (3), A (4), A (5)),
            when Sandia_Cell                      =>
              M.Sandia_Cell_Temperature
                (A (1), A (2), A (3), A (4), A (5), A (6)),
            when Faiman                           =>
              M.Faiman_Temperature (A (1), A (2), A (3), A (4), A (5)),
            when Pvsyst                           =>
              M.Pvsyst_Temperature
                (A (1), A (2), A (3), A (4), A (5), A (6), A (7)),
            when Ross                             =>
              M.Ross_Temperature (A (1), A (2), A (3)),
            when Noct_Simple                      =>
              M.Noct_Simple_Temperature (A (1), A (2), A (3), A (4), A (5)),
            when Generic_Linear                   =>
              M.Generic_Linear_Temperature
                (A (1), A (2), A (3), A (4), A (5), A (6), A (7)),
            when Haurwitz_Ghi                     =>
              Convert (C.Haurwitz_Ghi (A (1))),
            when Ineichen_Perez                   =>
              Pick_C
                (C.Ineichen_Perez (A (1), A (2), A (3), A (4), A (5)), Field),
            when Clearness_Index                  =>
              Convert (D.Clearness_Index (A (1), A (2), A (3))),
            when Erbs_Diffuse_Fraction            =>
              Convert (D.Erbs_Diffuse_Fraction (A (1))),
            when Erbs                             =>
              Pick_D (D.Erbs (A (1), A (2), A (3)), Field),
            when Boland_Diffuse_Fraction          =>
              Convert (D.Boland_Diffuse_Fraction (A (1), A (2), A (3))),
            when Boland                           =>
              Pick_D (D.Boland (A (1), A (2), A (3), A (4), A (5)), Field),
            when Orgill_Hollands_Diffuse_Fraction =>
              Convert (D.Orgill_Hollands_Diffuse_Fraction (A (1))),
            when Orgill_Hollands                  =>
              Pick_D (D.Orgill_Hollands (A (1), A (2), A (3)), Field),
            when Closure_Dni                      =>
              Convert (D.Closure_Dni (A (1), A (2), A (3))),
            when Closure_Ghi                      =>
              Convert (D.Closure_Ghi (A (1), A (2), A (3))),
            when Closure_Dhi                      =>
              Convert (D.Closure_Dhi (A (1), A (2), A (3))),
            when Clearsky_Index                   =>
              Convert (D.Clearsky_Index (A (1), A (2), A (3))),
            when Airmass_Kasten1966               =>
              Convert (D.Airmass_Kasten1966 (A (1))),
            when Disc_Kn                          =>
              Convert (D.Disc_Kn (A (1), A (2))),
            when Disc                             =>
              Convert (D.Disc (A (1), A (2), A (3), A (4))));
      function Temp (N : Model; A : Args) return Real
      is (Eval (N, A).Value);
      function Tag (R : Result) return String
      is (if R.Ok
          then "-"
          elsif R.Failure.Kind = No_Value
          then "NoValue"
          else "InvalidInput:" & Texts.To_String (R.Failure.Name));
      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive);
      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive) is
         function Field (I : Positive) return String
         is (Line (F (I).First .. F (I).Last));
         function Number (I : Positive) return Long_Float;
         function Number (I : Positive) return Long_Float is
            V : Long_Float;
         begin
            Assert (Parse (Field (I), V), "bad number" & Num'Image);
            return V;
         end Number;
         Main        : constant Boolean := Cols > 13;
         Closure     : constant Boolean := Cols = 9;
         Offset      : constant Positive := (if Main then 2 else 1);
         E           : constant Positive :=
           (if Main then 13 elsif Closure then 5 else 9);
         S           : constant Positive := E + (if Main then 3 else 2);
         A           : Args := [others => 0.0];
         R           : Result;
         I           : Positive;
         Y, O, Bound : Long_Float;
         Context     : constant String := Field (1) & Num'Image;
      begin
         for N in Model loop
            if Ada.Characters.Handling.To_Lower (N'Image)
              & (if N <= Generic_Linear then "_temperature" else "")
              = Field (1)
            then
               for I in 1 .. (if Closure then 3 else 7) loop
                  if Field (I + Offset) /= "-" then
                     A (I) := Real (Number (I + Offset));
                  end if;
               end loop;
               R := Eval (N, A, (if Main then Field (2) else "ghi"));
               I := Model'Pos (N) + 1;
               Defaults (N) := (if Rows (I) = 0 then A else Defaults (N));
               Rows (I) := Rows (I) + 1;
               Assert (Tag (R) = Field (E), Context & " " & Tag (R));
               Errors (I) := Errors (I) + (if R.Ok then 0 else 1);
               if R.Ok then
                  Y := Long_Float (R.Value);
                  O := Number (E + 1);
                  Bound :=
                    Number (S + 1)
                    * Long_Float (Real'Model_Epsilon)
                    * Number (S);
                  Assert (abs (Y - O) <= Bound, Context & " route O");
                  if Field (S + 2) /= "-" then
                     Assert
                       (abs (Y - Number (S + 2))
                        <= Bound + abs (Number (S + 2) - O),
                        Context & " route X");
                  end if;
               end if;
            end if;
         end loop;
      end Row;
      function Replay is new Read (Row);
      function Replay_Closure is new Read (Row, Default_Columns => 9);
      procedure Properties;
      procedure Properties is
         type Values is array (Positive range <>) of Real;
         A, B : Args;
      begin
         for N in Sandia_Module .. Generic_Linear loop
            for Air of Values'([-40.0, 0.0, 25.0, 65.0]) loop
               for Wind of Values'([0.0, 2.0, 5.0, 10.0]) loop
                  A := Defaults (N);
                  A (1) := 0.0;
                  A (2) := Air;
                  if N not in Ross | Noct_Simple then
                     A (3) := Wind;
                  end if;
                  Assert (Temp (N, A) = Air, "zero poa");
                  A (1) := 600.0;
                  B := A;
                  B (1) := 1000.0;
                  Assert (Temp (N, B) > Temp (N, A), "poa");
                  if N not in Ross | Noct_Simple then
                     B := A;
                     B (3) := Wind + 2.0;
                     Assert (Temp (N, B) <= Temp (N, A), "wind");
                  end if;
               end loop;
            end loop;
            A := Defaults (N);
            A (1 .. 2) := [Real'Last, Real'Last];
            if N not in Ross | Noct_Simple then
               A (3) := 0.0;
            end if;
            Assert (Tag (Eval (N, A)) = "NoValue", "overflow");
         end loop;
         A := [Real'Last, 0.0, 0.0, 0.0, 0.0, 1000.0, 0.0];
         Assert (Tag (Eval (Sandia_Cell, A)) = "NoValue", "cell overflow");
         Defaults (Sandia_Module) := Defaults (Sandia_Cell);
         for Poa of Values'([200.0, 600.0, 1000.0]) loop
            for Dt of Values'([-3.0, 0.0, 3.0]) loop
               A := Defaults (Sandia_Cell);
               A (1) := Poa;
               A (6) := Dt;
               Assert
                 (abs (Temp (Sandia_Cell, A)
                       - Temp (Sandia_Module, A)
                       - Poa / 1000.0 * Dt)
                  <= 32.0 * Real'Model_Epsilon * abs (Poa / 1000.0 * Dt),
                  "cell correction");
            end loop;
         end loop;
      end Properties;
      procedure Must (Condition : Boolean);
      procedure Must (Condition : Boolean) is
      begin
         Assert (Condition, "irradiance property");
      end Must;
      procedure Irradiance_Properties;
      procedure Irradiance_Properties is
         function R (V : Long_Float) return Real
         is (Real (V));
         Rad                         : constant Real :=
           R (0.017453292519943295);
         Prev, Prev_Tl               : Real := Real'Last;
         Z, F, Cosine, Ghi, Dni, Dhi : Real;
         A                           : Args;
         procedure Check_Balance;
         procedure Check_Balance is
         begin
            for I in 0 .. 180 loop
               Z := Real (I);
               F := C.Haurwitz_Ghi (Z).Value;
               Must ((if I < 90 then F < Prev else F = 0.0));
               Prev := F;
               Cosine := Math.Cos (Z * Rad);
               for N in Ineichen_Perez .. Erbs loop
                  if N in Ineichen_Perez | Erbs then
                     A :=
                       (if N = Erbs
                        then [500.0, Z, 1361.0, others => 0.0]
                        else [Z, 1.0, 3.0, 0.0, 1361.0, others => 0.0]);
                     if N = Ineichen_Perez and I < 90 then
                        A (2) :=
                          1.0
                          / (Cosine
                             + Real (Long_Float'(0.50572))
                               * Math."**" (R (96.07995) - Z, R (-1.6364)));
                     end if;
                     Ghi := Eval (N, A, "ghi").Value;
                     Dni := Eval (N, A, "dni").Value;
                     Dhi := Eval (N, A, "dhi").Value;
                     Must (Ghi >= 0.0 and Dni >= 0.0 and Dhi >= 0.0);
                     Must
                       (abs (Dni * Cosine + Dhi - Ghi)
                        <= 32.0 * Real'Model_Epsilon * Ghi);
                     if N = Erbs then
                        Must (Ghi = 500.0);
                        Must (I < 87 or (Dni = 0.0 and Dhi = Ghi));
                     else
                        Must
                          (I < 90 or (Ghi = 0.0 and Dni = 0.0 and Dhi = 0.0));
                     end if;
                  end if;
               end loop;
               F := D.Clearness_Index (500.0, Z, 1361.0).Value;
               Must (F in 0.0 .. 1.0);
            end loop;
         end Check_Balance;
      begin
         Check_Balance;
         for I in 0 .. 100 loop
            F := D.Erbs_Diffuse_Fraction (Real (I) / 100.0).Value;
            Must (F >= R (0.1645) and F <= 1.0);
         end loop;
         for I in 2 .. 5 loop
            F := C.Ineichen_Perez (30.0, 1.2, Real (I), 0.0, 1361.0).Value.Ghi;
            Must (F < Prev_Tl);
            Prev_Tl := F;
         end loop;
         Must (D.Erbs_Diffuse_Fraction (0.0).Value = 1.0);
         Must (D.Erbs_Diffuse_Fraction (1.0).Value = R (0.165));
         Must (D.Erbs_Diffuse_Fraction (R (0.79223)).Value < R (0.165));
         Must
           (D.Erbs_Diffuse_Fraction (R (0.22)).Value
            = 1.0 - R (0.09) * R (0.22));
         F := D.Erbs_Diffuse_Fraction (R (0.8)).Value;
         Must (F > R (0.165) and F < R (0.166));
         Must
           (D.Erbs (0.0, 45.0, 1361.0).Value
            = D.Types.Components'(0.0, 0.0, 0.0));
         Must
           (abs (D.Clearness_Index (50.0, 90.0, 1361.0).Value
                 - 50.0 / (1361.0 * R (0.065)))
            <= Real'Model_Epsilon);
         Must (D.Clearness_Index (2000.0, 0.0, 1361.0).Value = 1.0);
         Must (D.Clearness_Index (0.0, 90.0, Real'Succ (0.0)).Value = 1.0);
      end Irradiance_Properties;
      function Sample (Z : Real) return Values is
         P : constant C.Components_Result :=
           C.Ineichen_Perez (Z, Real (Float'(1.2)), 3.0, 0.0, 1361.0);
         Q : constant D.Components_Result := D.Erbs (500.0, Z, 1361.0);
         K : constant Real := D.Clearness_Index (500.0, Z, 1361.0).Value;
      begin
         return
           [Long_Float (C.Haurwitz_Ghi (Z).Value),
            Long_Float (P.Value.Ghi),
            Long_Float (P.Value.Dni),
            Long_Float (P.Value.Dhi),
            Long_Float (K),
            Long_Float (D.Erbs_Diffuse_Fraction (K).Value),
            Long_Float (Q.Value.Ghi),
            Long_Float (Q.Value.Dni),
            Long_Float (Q.Value.Dhi)];
      end Sample;
      procedure Invalid_Is
        (R : Result; Name : String; Reason : String := "must be finite");
      procedure Invalid_Is
        (R : Result; Name : String; Reason : String := "must be finite") is
      begin
         Assert (not R.Ok and then R.Failure = Invalid (Name, Reason), Name);
      end Invalid_Is;
      procedure Check is
         Nan    : constant Real := Real (Lm.Log (-1.0));
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      begin
         Assert (Replay ("../tests/fixtures/values" & Suffix).Ok, "main");
         Assert
           (Replay ("../tests/data/cell_temperature_more" & Suffix).Ok,
            "extra");
         Assert (Rows (1 .. 4) = [142, 80, 82, 154], "fixture rows");
         Assert (Rows (5) + Rows (6) + Rows (7) = 378, "extra rows");
         Assert
           (Replay ("../tests/data/decomposition_more" & Suffix).Ok,
            "decomposition");
         Assert
           (Replay_Closure ("../tests/data/closure" & Suffix).Ok, "closure");
         Assert (Replay ("../tests/data/disc" & Suffix).Ok, "disc");
         Assert
           (abs (D.Disc (600.0, 40.0, 1361.0, 1.3).Value - 333.3651227)
            < 1.0e-3,
            "disc documented example");
         Assert
           (abs (D.Airmass_Kasten1966 (40.0).Value - 1.3036795) < 1.0e-5,
            "airmass_kasten1966 documented example");
         Assert
           (abs (D.Disc_Kn (0.5, 1.5).Value - 0.1604753) < 1.0e-5,
            "disc_kn documented example");
         Assert
           (Rows (21) = 14 and Rows (22) = 88 and Rows (23) = 215,
            "disc rows");
         Assert
           (Errors (21) = 5 and Errors (22) = 8 and Errors (23) = 15,
            "disc errors");
         Assert (Rows (8 .. 12) = [19, 272, 82, 15, 92], "irradiance rows");
         Assert (Errors (8 .. 12) = [4, 20, 12, 4, 12], "irradiance errors");
         for I in 13 .. 20 loop
            Assert
              (Rows (I) > 0 and Errors (I) > 0, "extra irradiance coverage");
         end loop;
         for Z of Args'([30.0, 100.0, 90.0, 180.0, 0.0, 60.0, 87.0]) loop
            Invalid_Is
              (Pick_C (C.Ineichen_Perez (Z, 0.0, 0.5, -1001.0, 0.0), "ghi"),
               "air_mass",
               "must be finite and greater than 0");
            Invalid_Is
              (Pick_C (C.Ineichen_Perez (Z, 1.0, 0.5, -1001.0, 0.0), "ghi"),
               "linke_turbidity",
               Interval);
            Invalid_Is
              (Pick_C (C.Ineichen_Perez (Z, 1.0, 3.0, -1001.0, 0.0), "ghi"),
               "altitude",
               Interval);
            Invalid_Is
              (Pick_C (C.Ineichen_Perez (Z, 1.0, 3.0, 0.0, 0.0), "ghi"),
               "dni_extra",
               "must be finite and greater than 0");
         end loop;
         Invalid_Is
           (Convert (D.Clearness_Index (-1.0, Nan, 0.0)), "ghi", Interval);
         Invalid_Is (Pick_D (D.Erbs (-1.0, Nan, 0.0), "ghi"), "ghi", Interval);
         Invalid_Is
           (Pick_D (D.Erbs (0.0, 181.0, 0.0), "ghi"), "zenith", Interval);
         Assert
           (Tag (Convert (D.Closure_Ghi (Real'Last, Real'Last, 0.0)))
            = "NoValue",
            "overflow");
         Assert
           (Tag (Convert (D.Closure_Dni (Real'Last, 0.0, 89.9))) = "NoValue",
            "overflow");
         Properties;
         Irradiance_Properties;
         Invalid_Is
           (M.Sandia_Cell_Temperature (Real'Last, 25.0, 0.0, 1000.0, 0.0, Nan),
            "delta_t");
         Invalid_Is
           (M.Sandia_Cell_Temperature (600.0, 25.0, 2.0, Nan, 0.0, Nan), "a");
         Invalid_Is
           (M.Pvsyst_Temperature (-1.0, Nan, -1.0, 0.0, -1.0, 1.0, 2.0),
            "poa_global",
            Interval);
      end Check;
   end Precision_Checks;
   package Float_Checks is new Precision_Checks (Float);
   package Long_Float_Checks is new Precision_Checks (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      A, B   : Values;
      Eps    : constant Long_Float := Long_Float (Float'Model_Epsilon);
      Bounds : constant Values :=
        [1 .. 4 => 1.0E-5,
         5      => 8.0 * Eps,
         6      => 64.0 * Eps,
         others => 512.0 * Eps];
   begin
      for Z in 0 .. 90 loop
         A := Float_Checks.Sample (Float (Z));
         B := Long_Float_Checks.Sample (Long_Float (Z));
         for I in A'Range loop
            Assert
              (abs (A (I) - B (I))
               <= Bounds (I)
                  * (if I in 5 .. 6
                     then 1.0
                     else Long_Float'Max (abs B (I), 1.0)),
               "irradiance f32 agrees with f64" & I'Image & Z'Image);
         end loop;
      end loop;
      Float_Checks.Check;
      Long_Float_Checks.Check;
   end Run;
end Cell_Temperature_Checks;
