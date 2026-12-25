with AUnit.Test_Cases;

--  Tests of the Ada measured overloads of Sunset_Hour_Angle, the three
--  tracker functions and Unix_To_Julian_Day against
--  tests/data/uncertain_reference.tsv. They run in the folder ada/.

package Second_Half_Tests is
   type Second_Half_Test_Case is new AUnit.Test_Cases.Test_Case
   with null record;

   overriding
   function Name (T : Second_Half_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Second_Half_Test_Case);
end Second_Half_Tests;
