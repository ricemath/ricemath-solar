package body Ricemath_Solar
  with SPARK_Mode => Off  --  Bounded strings are not in the SPARK subset.
is

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => Texts.To_Bounded_String (Name, Ada.Strings.Right),
         Reason => Texts.To_Bounded_String (Reason, Ada.Strings.Right));
   end Invalid;

   function No_Value_Error (Reason : String) return Error is
   begin
      return
        (Kind            => No_Value,
         No_Value_Reason =>
           Texts.To_Bounded_String (Reason, Ada.Strings.Right));
   end No_Value_Error;

   function Display (E : Error) return String is
   begin
      case E.Kind is
         when No_Error      =>
            return "";

         when Invalid_Input =>
            return
              "invalid input "
              & Texts.To_String (E.Name)
              & ": "
              & Texts.To_String (E.Reason);

         when No_Value      =>
            return "no value: " & Texts.To_String (E.No_Value_Reason);
      end case;
   end Display;

   package body Generic_Types is
      Clear      : constant Error := (Kind => No_Error);
      Nonfinite  : constant Error :=
        No_Value_Error ("the result is not a finite value of the type");
      function Finite (V : Real) return Boolean
      is (V >= -Real'Last and then V <= Real'Last);
      function Check_Finite (Name : String; V : Real) return Error
      is (if Finite (V) then Clear else Invalid (Name, "must be finite"));
      function Check_Range (Name : String; V, Lo, Hi : Real) return Error
      is (if Finite (V) and then V >= Lo and then V <= Hi
          then Clear
          else Invalid (Name, "must be finite and in its stated interval"));
      function Positive_Value (Name : String; V : Real) return Error
      is (if Finite (V) and then V > 0.0
          then Clear
          else Invalid (Name, "must be finite and greater than 0"));
      function "or" (Left, Right : Error) return Error
      is (if Left.Kind /= No_Error then Left else Right);
      function Value (V : Real) return Result
      is (if Finite (V)
          then (Ok => True, Value => V)
          else (Ok => False, Failure => Nonfinite));
   end Generic_Types;

end Ricemath_Solar;
