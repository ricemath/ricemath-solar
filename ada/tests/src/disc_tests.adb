with AUnit.Assertions;
with Ricemath_Solar.Fixtures;
with Ricemath_Solar.Disc;

package body Disc_Tests is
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
      package M is new Disc.Generic_Models (Real);
      type Values is array (1 .. 4) of Real;

      Rows       : Natural := 0;
      Error_Rows : Natural := 0;

      procedure Row
        (Line    : String;
         Fields  : Fixtures.Field_Array;
         Columns : Positive;
         Line_No : Positive);

      function Text (Line : String; F : Fixtures.Field_Range) return String
      is (Line (F.First .. F.Last));

      --  Columns: function, variant, a1 .. a10, error, o, o_dec, scale, k,
      --  x, mono.
      procedure Row
        (Line    : String;
         Fields  : Fixtures.Field_Array;
         Columns : Positive;
         Line_No : Positive)
      is
         Name  : constant String := Text (Line, Fields (1));
         Want  : constant String := Text (Line, Fields (13));
         A     : Values := [others => 0.0];
         O, X  : Long_Float;
         Scale : Long_Float;
         K     : Long_Float;
         N     : constant Positive :=
           (if Name = "airmass_kasten1966"
            then 1
            elsif Name = "disc_kn"
            then 2
            else 4);
         R     : M.Result;
         Eps   : constant Long_Float := Long_Float (Real'Epsilon);
      begin
         Assert (Columns = 19, "columns");
         Rows := Rows + 1;
         for I in 1 .. N loop
            declare
               V : Long_Float;
            begin
               Assert (Fixtures.Parse (Text (Line, Fields (I + 2)), V), "arg");
               A (I) := Real (V);
            end;
         end loop;
         R :=
           (if Name = "airmass_kasten1966"
            then M.Airmass_Kasten1966 (A (1))
            elsif Name = "disc_kn"
            then M.Disc_Kn (A (1), A (2))
            else M.Disc (A (1), A (2), A (3), A (4)));
         if Want /= "-" then
            Error_Rows := Error_Rows + 1;
            Assert
              (not R.Ok
               and then R.Failure.Kind = Invalid_Input
               and then "InvalidInput:" & Texts.To_String (R.Failure.Name)
                        = Want,
               "line" & Line_No'Image & ": expected " & Want);
            return;
         end if;
         Assert (R.Ok, "line" & Line_No'Image & ": unexpected error");
         Assert (Fixtures.Parse (Text (Line, Fields (14)), O), "o");
         Assert (Fixtures.Parse (Text (Line, Fields (16)), Scale), "scale");
         Assert (Fixtures.Parse (Text (Line, Fields (17)), K), "k");
         declare
            Y   : constant Long_Float := Long_Float (R.Value);
            Tol : constant Long_Float := K * Eps * Scale;
         begin
            Assert
              (abs (Y - O) <= Tol,
               "line" & Line_No'Image & ": got" & Y'Image & " want" & O'Image);
            if Text (Line, Fields (18)) /= "-" then
               Assert (Fixtures.Parse (Text (Line, Fields (18)), X), "x");
               Assert
                 (abs (Y - X) <= Tol + abs (X - O),
                  "line" & Line_No'Image & ": route X");
            end if;
         end;
      end Row;

      function Read_Rows is new Fixtures.Read (Row);

      function Replay (Path : String) return Natural is
         S : constant Fixtures.Status := Read_Rows (Path);
      begin
         Rows := 0;
         Assert (S.Ok, Fixtures.Image (S));
         Assert (Error_Rows > 20, "invalid input rows");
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
      Assert (Replay_F64.Replay ("../tests/data/disc.tsv") > 300, "f64 rows");
      Assert
        (Replay_F32.Replay ("../tests/data/disc_f32.tsv") > 300, "f32 rows");
   end Test_Replay;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package M is new Disc.Generic_Models (Long_Float);
      R : constant M.Result := M.Disc (100.0, 90.0, 1361.0, 5.0);
      D : constant M.Result := M.Disc (600.0, 40.0, 1361.0, 1.3);
      Z : constant M.Result := M.Disc (0.0, 20.0, 1361.0, 2.0);
   begin
      Assert
        (not R.Ok
         and then R.Failure.Kind = Invalid_Input
         and then Texts.To_String (R.Failure.Name) = "zenith",
         "zenith 90");
      Assert
        (D.Ok and then D.Value > 0.0 and then D.Value < 1361.0, "example");
      Assert (Z.Ok and then Z.Value = 0.0, "zero ghi");
   end Test_Invalid;

   overriding
   function Name (T : Disc_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Disc");
   end Name;

   overriding
   procedure Register_Tests (T : in out Disc_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "reference rows");
      Register_Routine (T, Test_Invalid'Access, "invalid input and example");
   end Register_Tests;
end Disc_Tests;
