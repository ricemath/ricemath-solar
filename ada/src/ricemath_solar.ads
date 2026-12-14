with Ada.Strings.Bounded;

--  Solar position and irradiance functions. An error is a value, not an
--  exception. The texts are the Display texts of the Rust crate.
package Ricemath_Solar
  with SPARK_Mode => Off  --  Bounded strings are not in the SPARK subset.
is

   Version : constant String := "0.1.1";
   --  Equals the version of Cargo.toml.

   package Texts is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 96);

   type Error_Kind is (No_Error, Invalid_Input, No_Value);
   --  No_Error marks a result without an error.

   type Error (Kind : Error_Kind := No_Error) is record
      case Kind is
         when No_Error =>
            null;
         when Invalid_Input =>
            Name   : Texts.Bounded_String;
            Reason : Texts.Bounded_String;
         when No_Value =>
            No_Value_Reason : Texts.Bounded_String;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error;
   --  The Rust variant InvalidInput.

   function No_Value_Error (Reason : String) return Error;
   --  The Rust variant NoValue.

   function Display (E : Error) return String;
   --  The Rust Display text: "invalid input NAME: REASON" or
   --  "no value: REASON". An empty text for No_Error.

end Ricemath_Solar;
