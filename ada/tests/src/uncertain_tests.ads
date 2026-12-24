with AUnit.Test_Cases;

--  Tests of the Ada measured overloads of Cell_Temperature against
--  tests/data/uncertain_reference.tsv, and of the error, exact-input,
--  correlation and near-limit rules. They run in the folder ada/.

package Uncertain_Tests is
   type Uncertain_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Uncertain_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Uncertain_Test_Case);
end Uncertain_Tests;
