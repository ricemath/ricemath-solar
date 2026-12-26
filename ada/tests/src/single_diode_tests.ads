with AUnit.Test_Cases;

--  Replay of tests/data/single_diode.tsv and single_diode_f32.tsv, and
--  invalid inputs. They run in the folder ada/.

package Single_Diode_Tests is
   type Single_Diode_Test_Case is new AUnit.Test_Cases.Test_Case
   with null record;

   overriding
   function Name (T : Single_Diode_Test_Case) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Single_Diode_Test_Case);
end Single_Diode_Tests;
