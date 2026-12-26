with AUnit.Test_Cases;

--  Replay of tests/data/disc.tsv and disc_f32.tsv, and invalid inputs. They
--  run in the folder ada/.

package Disc_Tests is
   type Disc_Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Disc_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Disc_Test_Case);
end Disc_Tests;
