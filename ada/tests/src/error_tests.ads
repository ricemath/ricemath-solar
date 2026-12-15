with AUnit.Test_Cases;

package Error_Tests is
   type Error_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Error_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Error_Test_Case);
end Error_Tests;
