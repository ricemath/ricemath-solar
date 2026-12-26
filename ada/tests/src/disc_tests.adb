with AUnit.Assertions;
with Ricemath_Solar.Decomposition;
with Ricemath_Solar.Fixtures;
with Ricemath_Solar.Libm;

package body Disc_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar;
   use Ricemath_Solar.Fixtures;

   generic
      type Real is digits <>;
   package Precision_Checks is
      procedure Check;
   end Precision_Checks;

   package body Precision_Checks is
      package D is new Decomposition.Generic_Models (Real);
      type Args is array (1 .. 4) of Real;
      Rows, Errors : array (1 .. 3) of Natural := [others => 0];

      function Eval (Name : String; A : Args) return D.Result
      is (if Name = "airmass_kasten1966"
          then D.Airmass_Kasten1966 (A (1))
          elsif Name = "disc_kn"
          then D.Disc_Kn (A (1), A (2))
          else D.Disc (A (1), A (2), A (3), A (4)));

      function Tag (R : D.Result) return String
      is (if R.Ok
          then "-"
          elsif R.Failure.Kind = No_Value
          then "NoValue"
          else "InvalidInput:" & Texts.To_String (R.Failure.Name));

      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive);
      procedure Row (Line : String; F : Field_Array; Cols, Num : Positive) is
         pragma Unreferenced (Cols);
         function Field (I : Positive) return String
         is (Line (F (I).First .. F (I).Last));
         function Number (I : Positive) return Long_Float;
         function Number (I : Positive) return Long_Float is
            V : Long_Float;
         begin
            Assert (Parse (Field (I), V), "bad number" & Num'Image);
            return V;
         end Number;
         Name        : constant String := Field (1);
         Context     : constant String := Name & Num'Image;
         A           : Args := [others => 0.0];
         Count       : constant Positive :=
           (if Name = "airmass_kasten1966"
            then 1
            elsif Name = "disc_kn"
            then 2
            else 4);
         Slot        : constant Positive :=
           (if Name = "airmass_kasten1966"
            then 1
            elsif Name = "disc_kn"
            then 2
            else 3);
         R           : D.Result;
         Y, O, Bound : Long_Float;
      begin
         for I in 1 .. Count loop
            A (I) := Real (Number (I + 2));
         end loop;
         R := Eval (Name, A);
         Rows (Slot) := Rows (Slot) + 1;
         Assert (Tag (R) = Field (13), Context & " " & Tag (R));
         Errors (Slot) := Errors (Slot) + (if R.Ok then 0 else 1);
         if R.Ok then
            Y := Long_Float (R.Value);
            O := Number (14);
            Bound :=
              Number (17) * Long_Float (Real'Model_Epsilon) * Number (16);
            Assert (abs (Y - O) <= Bound, Context & " route O");
            if Field (18) /= "-" then
               Assert
                 (abs (Y - Number (18)) <= Bound + abs (Number (18) - O),
                  Context & " route X");
            end if;
         end if;
      end Row;

      function Replay is new Read (Row);

      procedure Check is
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         Nan    : constant Real := Real (Ricemath_Solar.Libm.Log (-1.0));
      begin
         Assert (Replay ("../tests/data/disc" & Suffix).Ok, "disc replay");
         Assert (Rows = [14, 88, 215], "disc rows");
         Assert (Errors = [5, 8, 15], "disc error rows");
         --  One invalid input for each function, and the limits.
         Assert
           (Tag (D.Disc (100.0, 90.0, 1361.0, 5.0)) = "InvalidInput:zenith",
            "zenith 90");
         Assert
           (Tag (D.Airmass_Kasten1966 (Nan)) = "InvalidInput:zenith",
            "nan zenith");
         Assert (Tag (D.Disc_Kn (1.5, 1.0)) = "InvalidInput:kt", "kt 1.5");
         Assert
           (D.Disc_Kn (0.5, 30.0).Value = D.Disc_Kn (0.5, 12.0).Value,
            "air mass cap");
         Assert (D.Disc (0.0, 20.0, 1361.0, 2.0).Value = 0.0, "zero ghi");
      end Check;
   end Precision_Checks;

   package Float_Checks is new Precision_Checks (Float);
   package Long_Float_Checks is new Precision_Checks (Long_Float);

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Check;
      Long_Float_Checks.Check;
   end Run;

   overriding
   function Name (T : Disc_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("DISC direct normal irradiance");
   end Name;

   overriding
   procedure Register_Tests (T : in out Disc_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Run'Access, "disc: both precisions");
   end Register_Tests;
end Disc_Tests;
