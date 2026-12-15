with Ricemath_Solar.Cell_Temperature;

separate (Fixture_Tests)
procedure Cell_Temperature_Tests (T : in out AUnit.Test_Cases.Test_Case'Class)
is
   pragma Unreferenced (T);
   --  Error tests intentionally pass IEEE NaN and infinity.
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
      subtype Result is M.Types.Result;
      type Args is array (1 .. 7) of Real;
      type Counts is array (1 .. 7) of Natural;
      Rows, Errors : Counts := [others => 0];
      function Id (Name : String) return Natural;
      function Id (Name : String) return Natural is
      begin
         if Name = "sandia_module_temperature" then
            return 1;
         elsif Name = "sandia_cell_temperature" then
            return 2;
         elsif Name = "faiman_temperature" then
            return 3;
         elsif Name = "pvsyst_temperature" then
            return 4;
         elsif Name = "ross_temperature" then
            return 5;
         elsif Name = "noct_simple_temperature" then
            return 6;
         elsif Name = "generic_linear_temperature" then
            return 7;
         end if;
         return 0;
      end Id;
      function Eval (N : Positive; A : Args) return Result;
      function Eval (N : Positive; A : Args) return Result is
      begin
         case N is
            when 1      =>
               return
                 M.Sandia_Module_Temperature
                   (A (1), A (2), A (3), A (4), A (5));

            when 2      =>
               return
                 M.Sandia_Cell_Temperature
                   (A (1), A (2), A (3), A (4), A (5), A (6));

            when 3      =>
               return M.Faiman_Temperature (A (1), A (2), A (3), A (4), A (5));

            when 4      =>
               return
                 M.Pvsyst_Temperature
                   (A (1), A (2), A (3), A (4), A (5), A (6), A (7));

            when 5      =>
               return M.Ross_Temperature (A (1), A (2), A (3));

            when 6      =>
               return
                 M.Noct_Simple_Temperature (A (1), A (2), A (3), A (4), A (5));

            when others =>
               return
                 M.Generic_Linear_Temperature
                   (A (1), A (2), A (3), A (4), A (5), A (6), A (7));
         end case;
      end Eval;
      procedure Row
        (Line    : String;
         Fields  : Field_Array;
         Columns : Positive;
         Line_No : Positive);
      procedure Row
        (Line    : String;
         Fields  : Field_Array;
         Columns : Positive;
         Line_No : Positive)
      is
         function Field (I : Positive) return String
         is (Line (Fields (I).First .. Fields (I).Last));
         function Number (I : Positive) return Long_Float;
         function Number (I : Positive) return Long_Float is
            V : Long_Float;
         begin
            Assert (Parse (Field (I), V), "bad number at" & Line_No'Image);
            return V;
         end Number;
         N       : constant Natural := Id (Field (1));
         Main    : constant Boolean := Columns > 13;
         Offset  : constant Natural := (if Main then 2 else 1);
         E       : constant Positive := (if Main then 13 else 9);
         O       : constant Positive := E + 1;
         S       : constant Positive := (if Main then 16 else 11);
         K       : constant Positive := S + 1;
         X       : constant Positive := K + 1;
         A       : Args := [others => 0.0];
         Context : constant String := Field (1) & " line" & Line_No'Image;
      begin
         if N = 0 then
            return;
         end if;
         for I in A'Range loop
            if Field (I + Offset) /= "-" then
               A (I) := Real (Number (I + Offset));
            end if;
         end loop;
         declare
            R : constant Result := Eval (N, A);
         begin
            Rows (N) := Rows (N) + 1;
            if Field (E) = "-" then
               Assert
                 (R.Ok,
                  Context & (if R.Ok then "" else ": " & Display (R.Failure)));
               declare
                  Y      : constant Long_Float := Long_Float (R.Value);
                  Oracle : constant Long_Float := Number (O);
                  Bound  : constant Long_Float :=
                    Number (K) * Long_Float (Real'Model_Epsilon) * Number (S);
               begin
                  Assert (abs (Y - Oracle) <= Bound, Context & " route O");
                  if Field (X) /= "-" then
                     Assert
                       (abs (Y - Number (X))
                        <= Bound + abs (Number (X) - Oracle),
                        Context & " route X");
                  end if;
               end;
            else
               Errors (N) := Errors (N) + 1;
               Assert (not R.Ok, Context & " expected error");
               if Field (E) = "NoValue" then
                  Assert (R.Failure.Kind = No_Value, Context);
               else
                  Assert (R.Failure.Kind = Invalid_Input, Context);
                  Assert
                    (Field (E)
                     = "InvalidInput:" & Texts.To_String (R.Failure.Name),
                     Context);
               end if;
            end if;
         end;
      end Row;
      function Replay is new Read (Row);
      procedure Replay_File (Path : String);
      procedure Replay_File (Path : String) is
         S : constant Status := Replay (Path);
      begin
         Assert (S.Ok, Path & ": " & Image (S));
      end Replay_File;
      type Values is array (Positive range <>) of Real;
      Airs         : constant Values := [-40.0, 0.0, 25.0, 65.0];
      Winds        : constant Values := [0.0, 2.0, 5.0, 10.0];
      Poas         : constant Values := [0.0, 200.0, 600.0, 1000.0];
      function Arguments (N : Positive; Poa, Air, Wind : Real) return Args;
      function Arguments (N : Positive; Poa, Air, Wind : Real) return Args is
         C356 : constant Long_Float := -3.56;
         C075 : constant Long_Float := -0.075;
         C684 : constant Long_Float := 6.84;
         C01  : constant Long_Float := 0.1;
         C09  : constant Long_Float := 0.9;
         C06  : constant Long_Float := 0.6;
      begin
         case N is
            when 1 | 2  =>
               return [Poa, Air, Wind, Real (C356), Real (C075), 3.0, 0.0];

            when 3      =>
               return [Poa, Air, Wind, 25.0, Real (C684), 0.0, 0.0];

            when 4      =>
               return [Poa, Air, Wind, 29.0, 0.0, Real (C01), Real (C09)];

            when 5      =>
               return [Poa, Air, 45.0, 0.0, 0.0, 0.0, 0.0];

            when 6      =>
               return [Poa, Air, 45.0, Real (C01), Real (C09), 0.0, 0.0];

            when others =>
               return [Poa, Air, Wind, 20.0, 5.0, Real (C01), Real (C06)];
         end case;
      end Arguments;
      procedure Properties;
      procedure Properties is
         Old, Current : Result;
      begin
         for N in 1 .. 7 loop
            for Air of Airs loop
               for Wind of Winds loop
                  Current := Eval (N, Arguments (N, 0.0, Air, Wind));
                  Assert (Current.Ok and then Current.Value = Air, "zero poa");
               end loop;
            end loop;
            for Wind of Winds loop
               Old := Eval (N, Arguments (N, 0.0, 25.0, Wind));
               for I in 2 .. Poas'Last loop
                  Current := Eval (N, Arguments (N, Poas (I), 25.0, Wind));
                  Assert
                    (Current.Ok and then Current.Value > Old.Value,
                     "irradiance monotonicity");
                  Old := Current;
               end loop;
            end loop;
            for Poa of Poas loop
               Old := Eval (N, Arguments (N, Poa, 25.0, 0.0));
               for I in 2 .. Winds'Last loop
                  Current := Eval (N, Arguments (N, Poa, 25.0, Winds (I)));
                  Assert
                    (Current.Ok and then Current.Value <= Old.Value,
                     "wind monotonicity");
                  Old := Current;
               end loop;
            end loop;
         end loop;
         for I in 2 .. Poas'Last loop
            for D of Values'([-3.0, 0.0, 3.0]) loop
               declare
                  A        : Args := Arguments (2, Poas (I), 25.0, 2.0);
                  Expected : constant Real := Poas (I) / 1000.0 * D;
               begin
                  A (6) := D;
                  Current := Eval (2, A);
                  Old := Eval (1, A);
                  Assert
                    (abs (Current.Value - Old.Value - Expected)
                     <= 32.0 * Real'Model_Epsilon * abs (Expected),
                     "cell minus module correction");
               end;
            end loop;
         end loop;
         Assert
           (M.Ross_Temperature (800.0, 25.0, 45.0).Value = 50.0,
            "Ross nominal point");
         Assert
           (M.Noct_Simple_Temperature (800.0, 25.0, 45.0, 0.0, 1.0).Value
            = 50.0,
            "NOCT nominal point");
      end Properties;
      procedure Invalid_Is (R : Result; Name, Reason : String);
      procedure Invalid_Is (R : Result; Name, Reason : String) is
      begin
         Assert
           (not R.Ok and then R.Failure = Invalid (Name, Reason),
            "error kind, name and reason: " & Name);
      end Invalid_Is;
      procedure Edge_Cases;
      procedure Edge_Cases is
         Nan      : Long_Float;
         Interval : constant String :=
           "must be finite and in its stated interval";
         A        : Args;
         R        : Result;
      begin
         Assert (Parse ("nan", Nan), "NaN input");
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
            Interval);
         for N in 1 .. 7 loop
            A := Arguments (N, -1.0, Real (Nan), -1.0);
            Invalid_Is (Eval (N, A), "poa_global", Interval);
            if N <= 4 or N = 7 then
               A := Arguments (N, 600.0, 25.0, -1.0);
               Invalid_Is (Eval (N, A), "wind_speed", Interval);
            end if;
            A := Arguments (N, Real'Last, Real'Last, 0.0);
            if N in 1 .. 2 then
               A (4) := 1.0;
               A (5) := 0.0;
            elsif N = 3 then
               A (4) := 1.0;
               A (5) := 0.0;
            elsif N = 4 then
               A (4) := 1.0;
               A (5) := 0.0;
               A (6) := 0.0;
               A (7) := 1.0;
            elsif N = 7 then
               A (4) := 1.0;
               A (5) := 0.0;
            end if;
            R := Eval (N, A);
            Assert
              (not R.Ok
               and then R.Failure
                        = No_Value_Error
                            ("the result is not a finite value of the type"),
               "overflow");
         end loop;
         Invalid_Is
           (M.Pvsyst_Temperature (600.0, 25.0, 2.0, 29.0, 0.0, 1.0, 0.9),
            "module_efficiency",
            "must be finite and in its stated half-open interval");
         Invalid_Is
           (M.Faiman_Temperature (600.0, 25.0, 2.0, 0.0, 6.84),
            "u0",
            "must be finite and greater than 0");
      end Edge_Cases;
      procedure Check is
      begin
         if Real'Machine_Mantissa = 24 then
         Replay_File ("../tests/fixtures/values_f32.tsv");
         Replay_File ("../tests/data/cell_temperature_more_f32.tsv");
      else
         Replay_File ("../tests/fixtures/values.tsv");
         Replay_File ("../tests/data/cell_temperature_more.tsv");
      end if;
      Assert (Rows (1 .. 4) = [142, 80, 82, 154], "fixture rows");
      Assert (Errors (1 .. 4) = [14, 16, 18, 26], "error rows");
      Assert (Rows (5) + Rows (6) + Rows (7) = 378, "extra fixture rows");
      Properties;
      Edge_Cases;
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
