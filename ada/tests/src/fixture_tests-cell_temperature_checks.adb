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
      Rows     : Counts := [others => 0];
      type Model is
        (Sandia_Module,
         Sandia_Cell,
         Faiman,
         Pvsyst,
         Ross,
         Noct_Simple,
         Generic_Linear);
      type Samples is array (Model) of Args;
      Defaults : Samples;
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
         Offset      : constant Positive := (if Main then 2 else 1);
         E           : constant Positive := (if Main then 13 else 9);
         S           : constant Positive := (if Main then 16 else 11);
         A           : Args := [others => 0.0];
         R           : Result;
         I           : Positive;
         Y, O, Bound : Long_Float;
         Context     : constant String := Field (1) & Num'Image;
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
               R := Eval (N, A);
               I := Model'Pos (N) + 1;
               Defaults (N) := (if Rows (I) = 0 then A else Defaults (N));
               Rows (I) := Rows (I) + 1;
               Assert (Tag (R) = Field (E), Context);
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
      procedure Properties;
      procedure Properties is
         type Values is array (Positive range <>) of Real;
         A, B : Args;
      begin
         for N in Model loop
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
         declare
            S : constant Status :=
              Replay ("../tests/fixtures/values" & Suffix);
            T : constant Status :=
              Replay ("../tests/data/cell_temperature_more" & Suffix);
         begin
            Assert (S.Ok, Image (S));
            Assert (T.Ok, Image (T));
         end;
         Assert (Rows (1 .. 4) = [142, 80, 82, 154], "fixture rows");
         Assert (Rows (5) + Rows (6) + Rows (7) = 378, "extra rows");
         Properties;
         Invalid_Is
           (M.Sandia_Cell_Temperature (Real'Last, 25.0, 0.0, 1000.0, 0.0, Nan),
            "delta_t");
         Invalid_Is
           (M.Sandia_Cell_Temperature (600.0, 25.0, 2.0, Nan, 0.0, Nan), "a");
         Invalid_Is
           (M.Pvsyst_Temperature (-1.0, Nan, -1.0, 0.0, -1.0, 1.0, 2.0),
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
