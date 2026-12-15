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

end Ricemath_Solar;
