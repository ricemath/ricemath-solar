with AUnit.Assertions;
with Ricemath_Solar.Decomposition;
with Ricemath_Solar.Fixtures;

package body Disc_Tests is
   pragma Suppress (Validity_Check); --  Error rows pass NaN and infinity.
   pragma Suppress (Range_Check);
   use AUnit.Assertions;
   use Ricemath_Solar;
   use Ricemath_Solar.Fixtures;
   use type Texts.Bounded_String;

   generic
      type Real is digits <>;
      File : String;
   procedure Replay_File;

   procedure Replay_File is
      package D is new Decomposition.Generic_Models (Real);
      Eps          : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Rows, Errors : Natural := 0;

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
         function Arg (I : Positive) return Real
         is (if Field (I + 2) = "-" then 0.0 else Real (Number (I + 2)));
         Name    : constant String := Field (1);
         Context : constant String := File & " " & Name & Num'Image;
         R       : D.Result;
         Y, O    : Long_Float;
         Bound   : Long_Float;
      begin
         if Name = "airmass_kasten1966" then
            R := D.Airmass_Kasten1966 (Arg (1));
         elsif Name = "disc_kn" then
            R := D.Disc_Kn (Arg (1), Arg (2));
         elsif Name = "disc" then
            R := D.Disc (Arg (1), Arg (2), Arg (3), Arg (4));
         else
            Assert (False, Context & ": unknown function");
            return;
         end if;
         Rows := Rows + 1;
         if R.Ok then
            Assert (Field (13) = "-", Context & ": value for an error row");
            Y := Long_Float (R.Value);
            O := Number (14);
            Bound := Number (17) * Eps * Number (16);
            Assert (abs (Y - O) <= Bound, Context & " route O");
            Assert
              (abs (Y - Number (18)) <= Bound + abs (Number (18) - O),
               Context & " route X");
         else
            Errors := Errors + 1;
            Assert
              (R.Failure.Kind = Invalid_Input
               and then Field (13)
                        = "InvalidInput:" & Texts.To_String (R.Failure.Name),
               Context & ": error " & Field (13));
         end if;
      end Row;

      function Read_Rows is new Read (Row);
      S : constant Status := Read_Rows (File);
   begin
      Assert (S.Ok, File & ": " & Image (S));
      Assert (Rows = 317, File & ": rows" & Rows'Image);
      Assert (Errors > 25, File & ": error rows" & Errors'Image);
   end Replay_File;

   procedure Replay_Float is new
     Replay_File (Float, "../tests/data/disc_f32.tsv");
   procedure Replay_Long is new
     Replay_File (Long_Float, "../tests/data/disc.tsv");

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_Float;
      Replay_Long;
   end Test_Replay;

   procedure Test_Invalid_And_Limits
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Invalid_And_Limits
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package D is new Decomposition.Generic_Models (Long_Float);
      Bad  : constant D.Result := D.Disc (100.0, 90.0, 1361.0, 5.0);
      Zero : constant D.Result := D.Disc (0.0, 20.0, 1361.0, 2.0);
   begin
      Assert
        (not Bad.Ok
         and then Texts.To_String (Bad.Failure.Name) = "zenith",
         "zenith 90 is an error");
      Assert (not D.Airmass_Kasten1966 (90.0).Ok, "air mass at 90");
      Assert (not D.Disc_Kn (1.1, 2.0).Ok, "kt above 1");
      Assert (Zero.Ok and then Zero.Value = 0.0, "zero ghi gives 0");
      Assert
        (D.Disc_Kn (0.5, 30.0).Value = D.Disc_Kn (0.5, 12.0).Value,
         "air mass is capped at 12");
   end Test_Invalid_And_Limits;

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
      Register_Routine
        (T, Test_Replay'Access, "reference files: both precisions");
      Register_Routine
        (T, Test_Invalid_And_Limits'Access, "invalid input and limits");
   end Register_Tests;
end Disc_Tests;
