with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Ricemath_Solar.Fixtures
  with SPARK_Mode => Off  --  Text_IO and float parsing are not in SPARK.
is

   pragma Suppress (Validity_Check);
   --  Infinity and NaN are built from bits, so the checks of -gnatVF stay off.

   function To_Real is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Plus_Infinity  : constant Long_Float := To_Real (16#7FF0_0000_0000_0000#);
   Minus_Infinity : constant Long_Float := To_Real (16#FFF0_0000_0000_0000#);
   Not_A_Number   : constant Long_Float := To_Real (16#7FF8_0000_0000_0000#);

   function Image (S : Status) return String is
   begin
      if S.Ok then
         return "ok" & S.Rows'Image & " rows";
      end if;
      return "line" & S.Line'Image & ": " & Texts.To_String (S.Reason);
   end Image;

   function Parse (Field : String; Value : out Long_Float) return Boolean is
      Text : constant String :=
        Ada.Characters.Handling.To_Lower (Ada.Strings.Fixed.Trim (Field, Ada.Strings.Both));
   begin
      Value := 0.0;
      if Text'Length = 0 then
         return False;
      elsif Text = "nan" or else Text = "+nan" or else Text = "-nan" then
         Value := Not_A_Number;
         return True;
      elsif Text = "inf" or else Text = "+inf" or else Text = "infinity"
        or else Text = "+infinity"
      then
         Value := Plus_Infinity;
         return True;
      elsif Text = "-inf" or else Text = "-infinity" then
         Value := Minus_Infinity;
         return True;
      end if;

      declare
         Body_Text : constant String :=
           (if Text (Text'First) = '+' then Text (Text'First + 1 .. Text'Last) else Text);
         Has_Dot : constant Boolean := Ada.Strings.Fixed.Index (Body_Text, ".") > 0;
         E_At    : constant Natural := Ada.Strings.Fixed.Index (Body_Text, "e");
         Fixed   : constant String :=
           (if Has_Dot then Body_Text
            elsif E_At > 0 then
              Body_Text (Body_Text'First .. E_At - 1) & ".0" & Body_Text (E_At .. Body_Text'Last)
            else Body_Text & ".0");
      begin
         Value := Long_Float'Value (Fixed);
         return True;
      exception
         when Constraint_Error =>
            Value := 0.0;
            return False;
      end;
   end Parse;

   function Read (Path : String) return Status is
      File    : Ada.Text_IO.File_Type;
      Line_No : Natural := 0;
      Columns : Natural := 0;
      Rows    : Natural := 0;

      function Fail (Reason : String) return Status is
        (Ok     => False,
         Line   => Positive'Max (Line_No, 1),
         Reason => Texts.To_Bounded_String (Reason, Ada.Strings.Right));

      procedure Split (Line : String; Fields : out Field_Array; Count : out Natural) is
         Start : Positive := Line'First;
      begin
         Fields := (others => (First => 1, Last => 0));
         Count := 0;
         for I in Line'First .. Line'Last + 1 loop
            if I > Line'Last or else Line (I) = ASCII.HT then
               Count := Count + 1;
               if Count <= Max_Columns then
                  Fields (Count) := (First => Start, Last => I - 1);
               end if;
               Start := I + 1;
            end if;
         end loop;
      end Split;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            return Fail ("cannot open " & Path);
      end;

      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : Field_Array;
            Count  : Natural;
         begin
            Line_No := Line_No + 1;
            if Line'Length = 0 or else Line (Line'First) = '#' then
               null;
            elsif Columns = 0 then
               if Line'Length < 9 or else Line (Line'First .. Line'First + 8) /= "function" & ASCII.HT then
                  Ada.Text_IO.Close (File);
                  return Fail ("no column line before the first row");
               end if;
               Split (Line, Fields, Count);
               if Count > Max_Columns then
                  Ada.Text_IO.Close (File);
                  return Fail ("too many columns");
               end if;
               Columns := Count;
            elsif Line'Length >= 9 and then Line (Line'First .. Line'First + 8) = "function" & ASCII.HT then
               null;  --  A column line that is repeated.
            else
               Split (Line, Fields, Count);
               if Count /= Columns then
                  Ada.Text_IO.Close (File);
                  return Fail ("bad row: expected" & Columns'Image & " fields, got" & Count'Image);
               end if;
               Rows := Rows + 1;
               Row (Line, Fields, Columns, Line_No);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Columns = 0 then
         return Fail ("no column line");
      end if;
      return (Ok => True, Rows => Rows);
   end Read;

end Ricemath_Solar.Fixtures;
