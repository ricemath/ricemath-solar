with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Fixture_Reader;

--  The replay helper (rules of tests/common/mod.rs): route O is
--  |y - o| <= k * eps * scale, route X is |y - x| <= k * eps * scale + |x - o|,
--  an error row names InvalidInput:NAME or NoValue. Route P (column mono) is
--  not yet done.
package Replay_Helper is

   Failed_Rows : exception;
   --  The message starts with "failed rows" and lists each failed row.

   package Arg_Vectors is new Ada.Containers.Vectors (Natural, Long_Float);

   type Outcome_Kind is (Value, Invalid_Input, No_Value);

   type Outcome is record
      Kind  : Outcome_Kind := Value;
      Y     : Long_Float := 0.0;
      Name  : Ada.Strings.Unbounded.Unbounded_String;
   end record;

   type Function_Access is
     access function
       (Variant : String; Args : Arg_Vectors.Vector) return Outcome;

   type Counts is record
      Rows       : Natural := 0;
      Error_Rows : Natural := 0;
   end record;

   function Replay
     (T       : Fixture_Reader.Table;
      Name    : String;
      F       : Function_Access;
      Epsilon : Long_Float) return Counts;
   --  Run F over all rows of the function Name. Raises Failed_Rows, and
   --  Fixture_Reader.Fixture_Error when no row has this function.

end Replay_Helper;
