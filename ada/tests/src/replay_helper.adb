package body Replay_Helper is
   use Ada.Strings.Unbounded;
   use Fixture_Reader;

   Invalid_Prefix : constant String := "InvalidInput:";

   function Args_Of
     (T : Table; Row : Field_Vectors.Vector) return Arg_Vectors.Vector;
   function Error_Failure (Want : String; Got : Outcome) return Boolean;

   function Args_Of
     (T : Table; Row : Field_Vectors.Vector) return Arg_Vectors.Vector
   is
      Result : Arg_Vectors.Vector;
   begin
      for I in 1 .. 10 loop
         declare
            Img   : constant String := Integer'Image (I);
            Field : constant String :=
              Row (Column (T, "a" & Img (Img'First + 1 .. Img'Last)));
         begin
            if not Is_Absent (Field) then
               Result.Append (Number (Field));
            end if;
         end;
      end loop;
      return Result;
   end Args_Of;

   function Error_Failure
     (Want : String; Got : Outcome) return Boolean
   is
   begin
      if Want'Length > Invalid_Prefix'Length
        and then Want (Want'First .. Want'First + Invalid_Prefix'Length - 1)
                 = Invalid_Prefix
      then
         return
           Got.Kind /= Invalid_Input
           or else To_String (Got.Name)
                   /= Want (Want'First + Invalid_Prefix'Length .. Want'Last);
      end if;
      return Got.Kind /= No_Value;
   end Error_Failure;

   function Replay
     (T       : Table;
      Name    : String;
      F       : Function_Access;
      Epsilon : Long_Float) return Counts
   is
      C_Function : constant Natural := Column (T, "function");
      C_Variant  : constant Natural := Column (T, "variant");
      C_Error    : constant Natural := Column (T, "error");
      C_O        : constant Natural := Column (T, "o");
      C_Scale    : constant Natural := Column (T, "scale");
      C_K        : constant Natural := Column (T, "k");
      C_X        : constant Natural := Column (T, "x");
      Result     : Counts;
      Failures   : Unbounded_String;
      Failed     : Natural := 0;

      procedure Fail (Text : String);
      procedure Check_Row (Row : Field_Vectors.Vector);

      procedure Fail (Text : String) is
      begin
         Failed := Failed + 1;
         Append (Failures, ASCII.LF & Text);
      end Fail;

      procedure Check_Row (Row : Field_Vectors.Vector) is
         Got   : constant Outcome :=
           F (Row (C_Variant), Args_Of (T, Row));
         At_Row : constant String := Name & " " & Row (C_Variant);
         O     : Long_Float;
         Bound : Long_Float;
      begin
         if Row (C_Error) /= "-" then
            Result.Error_Rows := Result.Error_Rows + 1;
            if Error_Failure (Row (C_Error), Got) then
               Fail (At_Row & ": expected " & Row (C_Error));
            end if;
            return;
         end if;
         if Got.Kind /= Value then
            Fail (At_Row & ": expected a value, got an error");
            return;
         end if;
         O := Number (Row (C_O));
         Bound := Number (Row (C_K)) * Epsilon * Number (Row (C_Scale));
         if Got.Y /= Got.Y or else abs (Got.Y - O) > Bound then
            Fail (At_Row & ": route O");
         end if;
         if not Is_Absent (Row (C_X)) then
            declare
               X : constant Long_Float := Number (Row (C_X));
            begin
               if Got.Y /= Got.Y or else abs (Got.Y - X) > Bound + abs (X - O)
               then
                  Fail (At_Row & ": route X");
               end if;
            end;
         end if;
      end Check_Row;
   begin
      for Row of T.Rows loop
         if Row (C_Function) = Name then
            Result.Rows := Result.Rows + 1;
            Check_Row (Row);
         end if;
      end loop;
      if Result.Rows = 0 then
         raise Fixture_Error with To_String (T.Name) & ": no rows of " & Name;
      end if;
      if Failed > 0 then
         raise Failed_Rows
           with "failed rows:" & Natural'Image (Failed) & To_String (Failures);
      end if;
      return Result;
   end Replay;

end Replay_Helper;
