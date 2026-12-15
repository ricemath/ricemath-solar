--  Reader for the .tsv fixture files of tests/fixtures/. Test support code.
--  The rules are those of tests/common/data.rs: a line that starts with '#'
--  is a comment, a line that starts with "function" and a tab is the column
--  line, and every other line is a row with one field for each column.

package Ricemath_Solar.Fixtures
  with SPARK_Mode => Off  --  Text_IO and float parsing are not in SPARK.
is

   Max_Columns : constant := 32;

   type Field_Range is record
      First : Positive := 1;
      Last  : Natural := 0;  --  Last < First: an empty field.
   end record;

   type Field_Array is array (1 .. Max_Columns) of Field_Range;

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Rows : Natural := 0;  --  The number of data rows read.

         when False =>
            Line   : Positive := 1;  --  The line number of the bad row.
            Reason : Texts.Bounded_String;
      end case;
   end record;

   function Image (S : Status) return String;
   --  "ok N rows", or "line N: REASON".

   function Parse (Field : String; Value : out Long_Float) return Boolean;
   --  Reads a field. NaN, inf, +inf, -inf and infinity are accepted in any
   --  case. False for an empty or bad field, with Value set to 0.0.

   generic
      with procedure Row
        (Line    : String;
         Fields  : Field_Array;
         Columns : Positive;
         Line_No : Positive);
   function Read (Path : String) return Status;
   --  Calls Row for each data row. A row with a wrong number of fields, or a
   --  file with no column line, gives an error that names the line.

end Ricemath_Solar.Fixtures;
