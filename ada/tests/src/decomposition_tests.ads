with AUnit.Test_Cases;

--  Tests of the Ada measured overloads of Decomposition against
--  tests/data/uncertain_reference.tsv. They run in the folder ada/.

package Decomposition_Tests is
   type Decomposition_Test_Case is
     new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Decomposition_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Decomposition_Test_Case);
end Decomposition_Tests;
