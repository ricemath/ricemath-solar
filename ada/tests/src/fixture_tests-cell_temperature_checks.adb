with Ada.Characters.Handling;
with Ricemath_Solar.Cell_Temperature;

separate (Fixture_Tests)
package body Cell_Temperature_Checks is
   --  Error cases pass IEEE NaN and infinity to the public checks.
   pragma Suppress (Validity_Check);
   pragma Suppress (Range_Check);
   use Ricemath_Solar;
   generic
      type Real is digits <>;
   package Precision_Checks is
      procedure Check;
   end Precision_Checks;
   package body Precision_Checks is
      package M is new Cell_Temperature.Generic_Models (Real);
      subtype Result is M.Result;
      type Args is array (1 .. 7) of Real;
      type Counts is array (1 .. 7) of Natural;
      Rows, Errors : Counts := [others => 0];
      type Model is
        (Sandia_Module,
         Sandia_Cell,
         Faiman,
         Pvsyst,
         Ross,
         Noct_Simple,
         Generic_Linear);
      function Eval (N : Model; A : Args) return Result
      is (case N is
            when Sandia_Module  =>
              M.Sandia_Module_Temperature (A (1), A (2), A (3), A (4), A (5)),
            when Sandia_Cell    =>
              M.Sandia_Cell_Temperature
                (A (1), A (2), A (3), A (4), A (5), A (6)),
            when Faiman         =>
              M.Faiman_Temperature (A (1), A (2), A (3), A (4), A (5)),
            when Pvsyst         =>
              M.Pvsyst_Temperature
                (A (1), A (2), A (3), A (4), A (5), A (6), A (7)),
            when Ross           => M.Ross_Temperature (A (1), A (2), A (3)),
            when Noct_Simple    =>
              M.Noct_Simple_Temperature (A (1), A (2), A (3), A (4), A (5)),
            when Generic_Linear =>
              M.Generic_Linear_Temperature
                (A (1), A (2), A (3), A (4), A (5), A (6), A (7)));
      function Temperature (N : Model; A : Args) return Real
      is (Eval (N, A).Value);
      procedure Row
        (Line    : String;
         Fields  : Field_Array;
         Columns : Positive;
         Line_No : Positive)
      is
         function Field (I : Positive) return String
         is (Line (Fields (I).First .. Fields (I).Last));
         function Number (I : Positive) return Long_Float is
            V : Long_Float;
         begin
            Assert (Parse (Field (I), V), "bad number" & Line_No'Image);
            return V;
         end Number;
         Main    : constant Boolean := Columns > 13;
         Offset  : constant Positive := (if Main then 2 else 1);
         E       : constant Positive := (if Main then 13 else 9);
         S       : constant Positive := (if Main then 16 else 11);
         A       : Args := [others => 0.0];
         Context : constant String := Field (1) & Line_No'Image;
      begin
         for N in Model loop
            if Ada.Characters.Handling.To_Lower (N'Image) & "_temperature"
              = Field (1)
            then
               for I in A'Range loop
                  if Field (I + Offset) /= "-" then
                     A (I) := Real (Number (I + Offset));
                  end if;
               end loop;
               declare
                  R : constant Result := Eval (N, A);
                  I : constant Positive := Model'Pos (N) + 1;
               begin
                  Rows (I) := Rows (I) + 1;
                  Assert (R.Ok = (Field (E) = "-"), Context);
                  if R.Ok then
                     declare
                        Y     : constant Long_Float := Long_Float (R.Value);
                        O     : constant Long_Float := Number (E + 1);
                        Bound : constant Long_Float :=
                          Number (S + 1)
                          * Long_Float (Real'Model_Epsilon)
                          * Number (S);
                     begin
                        Assert (abs (Y - O) <= Bound, Context & " route O");
                        if Field (S + 2) /= "-" then
                           Assert
                             (abs (Y - Number (S + 2))
                              <= Bound + abs (Number (S + 2) - O),
                              Context & " route X");
                        end if;
                     end;
                  else
                     Errors (I) := Errors (I) + 1;
                     Assert
                       ((if Field (E) = "NoValue"
                         then R.Failure.Kind = No_Value
                         else
                           R.Failure.Kind = Invalid_Input
                           and then Field (E)
                                    = "InvalidInput:"
                                      & Texts.To_String (R.Failure.Name)),
                        Context);
                  end if;
               end;
            end if;
         end loop;
      end Row;
      function Replay is new Read (Row);
      procedure Replay_File (Path : String) is
         S : constant Status := Replay (Path);
      begin
         Assert (S.Ok, Path & ": " & Image (S));
      end Replay_File;
      procedure Properties is
         type Coefficients is array (1 .. 7) of Long_Float;
         type Defaults is array (Model) of Coefficients;
         --  Convert each coefficient through binary64, as in Rust.
         D    : constant Defaults :=
           [[0.0, 25.0, 0.0, -3.56, -0.075, 3.0, 0.0],
            [0.0, 25.0, 0.0, -3.56, -0.075, 3.0, 0.0],
            [0.0, 25.0, 0.0, 25.0, 6.84, 0.0, 0.0],
            [0.0, 25.0, 0.0, 29.0, 0.0, 0.1, 0.9],
            [0.0, 25.0, 45.0, 0.0, 0.0, 0.0, 0.0],
            [0.0, 25.0, 45.0, 0.1, 0.9, 0.0, 0.0],
            [0.0, 25.0, 0.0, 20.0, 5.0, 0.1, 0.6]];
         function Arguments (N : Model) return Args
         is ([for V of D (N) => Real (V)]);
         type Values is array (Positive range <>) of Real;
         A, B : Args;
      begin
         for N in Model loop
            for Air of Values'([-40.0, 0.0, 25.0, 65.0]) loop
               for Wind of Values'([0.0, 2.0, 5.0, 10.0]) loop
                  A := Arguments (N);
                  A (2) := Air;
                  if N not in Ross | Noct_Simple then
                     A (3) := Wind;
                  end if;
                  Assert (Temperature (N, A) = Air, "zero irradiance");
                  for Poa of Values'([0.0, 200.0, 600.0, 1000.0]) loop
                     A (1) := Poa;
                     B := A;
                     B (1) := Poa + 200.0;
                     Assert
                       (Temperature (N, B) > Temperature (N, A), "irradiance");
                     if N not in Ross | Noct_Simple then
                        B := A;
                        B (3) := Wind + 2.0;
                        Assert
                          (Temperature (N, B) <= Temperature (N, A), "wind");
                     end if;
                  end loop;
               end loop;
            end loop;
         end loop;
         for Poa of Values'([200.0, 600.0, 1000.0]) loop
            for Dt of Values'([-3.0, 0.0, 3.0]) loop
               A := Arguments (Sandia_Cell);
               A (1) := Poa;
               A (6) := Dt;
               Assert
                 (abs (Temperature (Sandia_Cell, A)
                       - Temperature (Sandia_Module, A)
                       - Poa / 1000.0 * Dt)
                  <= 32.0 * Real'Model_Epsilon * abs (Poa / 1000.0 * Dt),
                  "cell correction");
            end loop;
         end loop;
         Assert (M.Ross_Temperature (800.0, 25.0, 45.0).Value = 50.0, "Ross");
         Assert
           (M.Noct_Simple_Temperature (800.0, 25.0, 45.0, 0.0, 1.0).Value
            = 50.0,
            "NOCT");
      end Properties;
      procedure Invalid_Is (R : Result; Name, Reason : String) is
      begin
         Assert (not R.Ok and then R.Failure = Invalid (Name, Reason), Name);
      end Invalid_Is;
      procedure Check is
         Nan    : Long_Float;
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      begin
         Replay_File ("../tests/fixtures/values" & Suffix);
         Replay_File ("../tests/data/cell_temperature_more" & Suffix);
         Assert (Rows (1 .. 4) = [142, 80, 82, 154], "fixture rows");
         Assert (Errors (1 .. 4) = [14, 16, 18, 26], "error rows");
         Assert (Rows (5) + Rows (6) + Rows (7) = 378, "extra rows");
         Properties;
         Assert (Parse ("nan", Nan), "NaN");
         Invalid_Is
           (M.Sandia_Cell_Temperature
              (Real'Last, 25.0, 0.0, 1000.0, 0.0, Real (Nan)),
            "delta_t",
            "must be finite");
         Invalid_Is
           (M.Sandia_Cell_Temperature
              (600.0, 25.0, 2.0, Real (Nan), 0.0, Real (Nan)),
            "a",
            "must be finite");
         Invalid_Is
           (M.Pvsyst_Temperature (-1.0, Real (Nan), -1.0, 0.0, -1.0, 1.0, 2.0),
            "poa_global",
            "must be finite and in its stated interval");
      end Check;
   end Precision_Checks;
   package Float_Checks is new Precision_Checks (Float);
   package Long_Float_Checks is new Precision_Checks (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Check;
      Long_Float_Checks.Check;
   end Run;
end Cell_Temperature_Checks;
