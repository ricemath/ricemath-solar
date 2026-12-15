--  Reader for tests/fixtures/*.tsv, with the rules of tests/common/data.rs:
--  '#' starts a comment, "function" and a tab start the column line.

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
   function Parse (Field : String; Value : out Long_Float) return Boolean;
   --  NaN and infinities in any case. False if bad.
   generic
      with
        procedure Row
          (Line    : String;
           Fields  : Field_Array;
           Columns : Positive;
           Line_No : Positive);
      Default_Columns : Natural := 0;
   function Read (Path : String) return Status;
   --  Calls Row for each data row. A bad row gives an error with its line.
   --  Default_Columns permits tables without a column header; zero requires it.
end Ricemath_Solar.Fixtures;
