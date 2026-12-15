--  The example of docs/ada.md. A test keeps this file and its output equal
--  to the document.

package Example_Lines is

   procedure Run (Put : not null access procedure (Line : String));
   --  Calls Put once for each output line.

end Example_Lines;
