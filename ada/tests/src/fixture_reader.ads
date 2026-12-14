with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  The reader of the .tsv files of tests/fixtures/ (rules of
--  tests/common/mod.rs: lines that start with '#' are comments, the first
--  other line holds the column names, every row has as many fields).
package Fixture_Reader is

   Fixture_Error : exception;
   --  The message names the file and the line: "NAME:LINE: text".

   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Natural, String);

   package Row_Vectors is new
     Ada.Containers.Vectors (Natural, Field_Vectors.Vector, Field_Vectors."=");

   type Table is record
      Name    : Ada.Strings.Unbounded.Unbounded_String;
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Parse (Name, Text : String) return Table;
   --  Parse the text of a file. Raises Fixture_Error.

   function Read_File (Path : String) return Table;
   --  Read a file; the name in a message is the Path.

   function Column (T : Table; Name : String) return Natural;
   --  The index of a column. Raises Fixture_Error when it is absent.

   function Is_Absent (Field : String) return Boolean;
   --  True for "-" and for an empty field.

   function Number (Field : String) return Long_Float;
   --  Decimal text, "nan", "inf" and "-inf". Raises Fixture_Error.

end Fixture_Reader;
