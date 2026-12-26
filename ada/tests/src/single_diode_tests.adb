with AUnit.Assertions;
with Ricemath_Solar.Fixtures;
with Ricemath_Solar.Single_Diode;

package body Single_Diode_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar;
   pragma Suppress (Validity_Check); --  Fixture rows hold IEEE infinity.
   pragma Suppress (Overflow_Check);

   generic
      type Real is digits <>;
   package Replay_Checks is
      function Replay (Path : String) return Natural;
      --  The number of rows that match; every mismatch is an assertion.
   end Replay_Checks;

   package body Replay_Checks is
      package M is new Single_Diode.Generic_Models (Real);
      type Values is array (1 .. 10) of Real;

      Rows : Natural := 0;

      procedure Row
        (Line    : String;
         Fields  : Fixtures.Field_Array;
         Columns : Positive;
         Line_No : Positive);

      function Text (Line : String; F : Fixtures.Field_Range) return String
      is (Line (F.First .. F.Last));

      procedure Row
        (Line    : String;
         Fields  : Fixtures.Field_Array;
         Columns : Positive;
         Line_No : Positive)
      is
         Name         : constant String := Text (Line, Fields (1));
         Field        : constant String := Text (Line, Fields (16));
         Want         : constant String := Text (Line, Fields (12));
         A            : Values := [others => 0.0];
         O, Tol, X, Y : Long_Float;
         E            : Error;
         Got          : Real := 0.0;
         Ok           : Boolean := True;
         N            : constant Positive :=
           (if Name = "desoto_parameters"
            then 10
            elsif Name in "current_at_voltage" | "voltage_at_current"
            then 6
            else 5);
      begin
         Assert (Columns = 16, "columns");
         Rows := Rows + 1;
         for I in 1 .. N loop
            declare
               V : Long_Float;
            begin
               Assert (Fixtures.Parse (Text (Line, Fields (I + 1)), V), "arg");
               A (I) := Real (V);
            end;
         end loop;
         if Name = "desoto_parameters" then
            declare
               R : constant M.Desoto_Result :=
                 M.Desoto_Parameters
                   (A (1),
                    A (2),
                    A (3),
                    A (4),
                    A (5),
                    A (6),
                    A (7),
                    A (8),
                    A (9),
                    A (10));
            begin
               Ok := R.Ok;
               if Ok then
                  Got :=
                    (if Field = "il"
                     then R.Value.Il
                     elsif Field = "i0"
                     then R.Value.I0
                     elsif Field = "a"
                     then R.Value.A
                     elsif Field = "rs"
                     then R.Value.Rs
                     else R.Value.Rsh);
               else
                  E := R.Failure;
               end if;
            end;
         elsif Name = "max_power_point" then
            declare
               R : constant M.Max_Power_Result :=
                 M.Max_Power_Point (A (1), A (2), A (3), A (4), A (5));
            begin
               Ok := R.Ok;
               if Ok then
                  Got :=
                    (if Field = "v_mp"
                     then R.Value.V_Mp
                     elsif Field = "i_mp"
                     then R.Value.I_Mp
                     elsif Field = "p_mp"
                     then R.Value.P_Mp
                     elsif Field = "i_sc"
                     then R.Value.I_Sc
                     elsif Field = "v_oc"
                     then R.Value.V_Oc
                     else R.Value.Fill_Factor);
               else
                  E := R.Failure;
               end if;
            end;
         else
            declare
               R : constant M.Result :=
                 (if Name = "current_at_voltage"
                  then
                    M.Current_At_Voltage
                      (A (1), A (2), A (3), A (4), A (5), A (6))
                  elsif Name = "voltage_at_current"
                  then
                    M.Voltage_At_Current
                      (A (1), A (2), A (3), A (4), A (5), A (6))
                  elsif Name = "open_circuit_voltage"
                  then
                    M.Open_Circuit_Voltage (A (1), A (2), A (3), A (4), A (5))
                  else
                    M.Short_Circuit_Current
                      (A (1), A (2), A (3), A (4), A (5)));
            begin
               Ok := R.Ok;
               if Ok then
                  Got := R.Value;
               else
                  E := R.Failure;
               end if;
            end;
         end if;
         if Want /= "-" then
            Assert
              (not Ok
               and then E.Kind = Invalid_Input
               and then "InvalidInput:" & Texts.To_String (E.Name) = Want,
               "line" & Line_No'Image & ": expected " & Want);
            return;
         end if;
         Assert (Ok, "line" & Line_No'Image & ": unexpected error");
         Assert (Fixtures.Parse (Text (Line, Fields (13)), O), "o");
         Assert (Fixtures.Parse (Text (Line, Fields (14)), Tol), "tol");
         Y := Long_Float (Got);
         Assert
           (abs (Y - O) <= Tol,
            "line" & Line_No'Image & ": got" & Y'Image & " want" & O'Image);
         if Text (Line, Fields (15)) /= "-" then
            Assert (Fixtures.Parse (Text (Line, Fields (15)), X), "x");
            Assert
              (abs (Y - X) <= Tol + abs (X - O),
               "line" & Line_No'Image & ": route X");
         end if;
      end Row;

      function Read_Rows is new Fixtures.Read (Row);

      function Replay (Path : String) return Natural is
         S : constant Fixtures.Status := Read_Rows (Path);
      begin
         Rows := 0;
         Assert (S.Ok, Fixtures.Image (S));
         return S.Rows;
      end Replay;
   end Replay_Checks;

   package Replay_F64 is new Replay_Checks (Long_Float);
   package Replay_F32 is new Replay_Checks (Float);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Replay_F64.Replay ("../tests/data/single_diode.tsv") > 200,
         "f64 rows");
      Assert
        (Replay_F32.Replay ("../tests/data/single_diode_f32.tsv") > 200,
         "f32 rows");
   end Test_Replay;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package M is new Single_Diode.Generic_Models (Long_Float);
      R : constant M.Result :=
        M.Current_At_Voltage (-1.0, 6.0, 1.0E-10, 1.8, 0.3, 300.0);
      P : constant M.Desoto_Result :=
        M.Desoto_Parameters
          (1000.0,
           25.0,
           0.003,
           1.8,
           6.0,
           1.0E-10,
           300.0,
           0.3,
           1.121,
           -0.0002677);
   begin
      Assert
        (not R.Ok
         and then R.Failure.Kind = Invalid_Input
         and then Texts.To_String (R.Failure.Name) = "v",
         "negative voltage");
      Assert (P.Ok and then abs (P.Value.Il - 6.0) < 1.0E-12, "reference");
   end Test_Invalid;

   overriding
   function Name (T : Single_Diode_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Single_Diode");
   end Name;

   overriding
   procedure Register_Tests (T : in out Single_Diode_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "reference rows");
      Register_Routine (T, Test_Invalid'Access, "invalid input and example");
   end Register_Tests;
end Single_Diode_Tests;
