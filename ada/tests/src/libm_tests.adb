with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Solar.Float_Ops;
with Ricemath_Solar.Libm;

package body Libm_Tests is
   use AUnit.Assertions;
   use Ricemath_Solar;

   package Float_Ops_32 is new Ricemath_Solar.Float_Ops (Float);

   --  The expected bits of the Rust function are not yet available here: the
   --  checks compare with the Ada run time within 2 units in the last place,
   --  and the exact points of exp (0, special values) bit for bit.
   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Scalbn_Floor (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Float_Ops (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Exp (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : Long_Float := -40.0;
   begin
      Assert (Libm.Exp (0.0) = 1.0, "exp 0");
      Assert (Libm.Exp (-800.0) = 0.0, "exp underflow");
      Assert (Libm.Exp (800.0) > Long_Float'Last, "exp overflow");
      Assert (Libm.Exp (Long_Float'Last * 2.0) > Long_Float'Last, "exp inf");
      while X < 40.0 loop
         declare
            Want : constant Long_Float :=
              Ada.Numerics.Long_Elementary_Functions.Exp (X);
         begin
            Assert
              (abs (Libm.Exp (X) - Want) <= 2.0 * Want * Long_Float'Epsilon,
               "exp differs from the run time");
         end;
         X := X + 0.37;
      end loop;
   end Test_Exp;

   procedure Test_Scalbn_Floor (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Libm.Scalbn (1.0, 10) = 1024.0, "scalbn up");
      Assert (Libm.Scalbn (1.0, -1074) > 0.0, "scalbn to the smallest");
      Assert (Libm.Scalbn (1.0, 2000) > Long_Float'Last, "scalbn overflow");
      Assert (Libm.Floor (-1.5) = -2.0, "floor negative");
      Assert (Libm.Floor (2.5) = 2.0, "floor positive");
      Assert (Libm.Floor (1.0e300) = 1.0e300, "floor large");
   end Test_Scalbn_Floor;

   procedure Test_Float_Ops (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan : constant Float := Float_Ops_32.From_F64 (Long_Float'Last * 0.0);
   begin
      Assert (Float_Ops_32.From_F64 (1.0e300) > Float'Last, "narrow overflow");
      Assert (Float_Ops_32.Min (1.0, 2.0) = 1.0, "min");
      Assert (Float_Ops_32.Max (1.0, 2.0) = 2.0, "max");
      Assert (Float_Ops_32.Is_Finite (1.0), "finite");
      Assert (not Float_Ops_32.Is_Finite (Float_Ops_32.From_F64 (1.0e300)),
              "infinite");
      Assert (Float_Ops_32.Is_NaN (Nan), "nan");
      Assert (abs (Float_Ops_32.Degrees (Float_Ops_32.Radians (90.0)) - 90.0)
              < 1.0e-4, "radians and degrees");
   end Test_Float_Ops;

   overriding
   function Name (T : Libm_Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Libm ports and float helpers");
   end Name;

   overriding
   procedure Register_Tests (T : in out Libm_Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Exp'Access, "exp");
      Register_Routine (T, Test_Scalbn_Floor'Access, "scalbn and floor");
      Register_Routine (T, Test_Float_Ops'Access, "float helpers");
   end Register_Tests;
end Libm_Tests;
