with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Ricemath_Solar.Fixtures
  with SPARK_Mode => Off  --  Text_IO and float parsing are not in SPARK.
is

   pragma Suppress (Validity_Check);
   --  Infinity and NaN are built from bits: the checks of -gnatVF stay off.

   function To_Real is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Plus_Inf : constant Long_Float := To_Real (16#7FF0_0000_0000_0000#);
   Not_A_Number : constant Long_Float := To_Real (16#7FF8_0000_0000_0000#);

   Column_Start : constant String := "function" & ASCII.HT;

   function Image (S : Status) return String is
     (if S.Ok then "ok" & S.Rows'Image & " rows"
      else "line" & S.Line'Image & ": " & Texts.To_String (S.Reason));

   function Is_Column_Line (Line : String) return Boolean is
     (Line'Length >= Column_Start'Length
      and then Line (Line'First .. Line'First + Column_Start'Length - 1)
               = Column_Start);

   function Parse (Field : String; Value : out Long_Float) return Boolean is
      Text : constant String :=
        Ada.Characters.Handling.To_Lower
          (Ada.Strings.Fixed.Trim (Field, Ada.Strings.Both));
   begin
      Value := 0.0;
      if Text'Length = 0 then
         return False;
      elsif Text in "nan" | "+nan" | "-nan" then
         Value := Not_A_Number;
         return True;
      elsif Text in "inf" | "+inf" | "infinity" | "+infinity" then
         Value := Plus_Inf;
         return True;
      elsif Text in "-inf" | "-infinity" then
         Value := -Plus_Inf;
         return True;
      end if;
      Value := Long_Float'Value (Text);
      return True;
   exception
      when Constraint_Error =>
         Value := 0.0;
         return False;
   end Parse;

   procedure Split
     (Line : String; Fields : out Field_Array; Count : out Natural);

   procedure Split
     (Line : String; Fields : out Field_Array; Count : out Natural)
   is
      Start : Positive := Line'First;
   begin
      Fields := [others => (First => 1, Last => 0)];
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

   function Read (Path : String) return Status is
      File    : Ada.Text_IO.File_Type;
      Line_No : Natural := 0;
      Columns : Natural := 0;
      Rows    : Natural := 0;

      function Stop (Reason : String) return Status;

      function Stop (Reason : String) return Status is
      begin
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         return (Ok     => False,
                 Line   => Positive'Max (Line_No, 1),
                 Reason => Texts.To_Bounded_String
                             (Reason, Ada.Strings.Right));
      end Stop;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            return Stop ("cannot open " & Path);
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Fields : Field_Array;
            Count  : Natural;
         begin
            Line_No := Line_No + 1;
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, Fields, Count);
               if Columns = 0 then
                  if not Is_Column_Line (Line) or else Count > Max_Columns
                  then
                     return Stop ("no valid column line before the rows");
                  end if;
                  Columns := Count;
               elsif Is_Column_Line (Line) then
                  null;
               elsif Count /= Columns then
                  return Stop ("bad row: expected" & Columns'Image
                               & " fields, got" & Count'Image);
               else
                  Rows := Rows + 1;
                  Row (Line, Fields, Columns, Line_No);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return (if Columns = 0 then Stop ("no column line")
              else (Ok => True, Rows => Rows));
   end Read;

end Ricemath_Solar.Fixtures;
