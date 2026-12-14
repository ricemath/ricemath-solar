with AUnit.Test_Cases;

package Libm_Tests is
   type Libm_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Libm_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Libm_Test_Case);
end Libm_Tests;
