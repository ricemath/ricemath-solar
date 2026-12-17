with Ada.Text_IO;
with Example_Lines;

procedure Example is
   procedure Put (Line : String);

   procedure Put (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Put;
begin
   Example_Lines.Run (Put'Access);
end Example;
