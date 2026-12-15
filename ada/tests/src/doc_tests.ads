with AUnit.Test_Cases;

--  Tests of docs/ada.md: the example code, the example output and the
--  list of public functions. The tests run in the folder ada/.

package Doc_Tests is
   type Doc_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Doc_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Doc_Test_Case);
end Doc_Tests;
