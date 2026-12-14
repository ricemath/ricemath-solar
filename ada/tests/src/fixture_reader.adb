with Ada.Characters.Latin_1;
with Ada.Direct_IO;
with Ada.IO_Exceptions;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is
   use Ada.Strings.Unbounded;

   Tab : constant Character := Ada.Characters.Latin_1.HT;
   LF  : constant Character := Ada.Characters.Latin_1.LF;
   CR  : constant Character := Ada.Characters.Latin_1.CR;

   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Image (N : Natural) return String;
   procedure Split (Line : String; Into : out Field_Vectors.Vector);

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   procedure Split (Line : String; Into : out Field_Vectors.Vector) is
      Start : Positive := Line'First;
   begin
      Into.Clear;
      for I in Line'Range loop
         if Line (I) = Tab then
            Into.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Into.Append (Line (Start .. Line'Last));
   end Split;

   function Parse (Name, Text : String) return Table is
      Result  : Table;
      Fields  : Field_Vectors.Vector;
      Start   : Positive := Text'First;
      Line_No : Natural := 0;

      procedure Take (Line : String);

      procedure Take (Line : String) is
      begin
         Line_No := Line_No + 1;
         if Line'Length > 0 and then Line (Line'First) = '#' then
            return;
         end if;
         if Result.Columns.Is_Empty then
            if Line'Length = 0 then
               raise Fixture_Error
                 with Name & ":" & Image (Line_No) & ": missing header";
            end if;
            Split (Line, Result.Columns);
            return;
         end if;
         Split (Line, Fields);
         if Natural (Fields.Length) /= Natural (Result.Columns.Length) then
            raise Fixture_Error
              with
                Name
                & ":"
                & Image (Line_No)
                & ": got"
                & Ada.Containers.Count_Type'Image (Fields.Length)
                & " fields, want"
                & Ada.Containers.Count_Type'Image (Result.Columns.Length);
         end if;
         Result.Rows.Append (Fields);
      end Take;
   begin
      Result.Name := To_Unbounded_String (Name);
      for I in Text'Range loop
         if Text (I) = LF then
            if I > Start and then Text (I - 1) = CR then
               Take (Text (Start .. I - 2));
            else
               Take (Text (Start .. I - 1));
            end if;
            Start := I + 1;
         end if;
      end loop;
      if Start <= Text'Last then
         Take (Text (Start .. Text'Last));
      end if;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Name & ": missing header";
      end if;
      return Result;
   end Parse;

   function Read_File (Path : String) return Table is
      package Byte_IO is new Ada.Direct_IO (Character);
      File : Byte_IO.File_Type;
   begin
      Byte_IO.Open (File, Byte_IO.In_File, Path);
      declare
         Text : String (1 .. Natural (Byte_IO.Size (File)));
      begin
         for I in Text'Range loop
            Byte_IO.Read (File, Text (I));
         end loop;
         Byte_IO.Close (File);
         return Parse (Path, Text);
      end;
   exception
      when Ada.IO_Exceptions.Name_Error =>
         raise Fixture_Error with Path & ": cannot open";
   end Read_File;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Fixture_Error with To_String (T.Name) & ": no column " & Name;
   end Column;

   function Is_Absent (Field : String) return Boolean
   is (Field = "-" or else Field = "");

   function Number (Field : String) return Long_Float is
   begin
      if Field = "nan" then
         return To_Float (16#7FF8_0000_0000_0000#);
      elsif Field = "inf" then
         return To_Float (16#7FF0_0000_0000_0000#);
      elsif Field = "-inf" then
         return To_Float (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Field & """";
   end Number;

end Fixture_Reader;
