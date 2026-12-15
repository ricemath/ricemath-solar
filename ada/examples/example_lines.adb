with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Solar.Cell_Temperature;
with Ricemath_Solar.Time;

package body Example_Lines is

   package Temperature is new
     Ricemath_Solar.Cell_Temperature.Generic_Models (Long_Float);

   function Image (V : Long_Float) return String;

   function Image (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, V, Aft => 2, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   procedure Run (Put : not null access procedure (Line : String)) is
      Module : constant Temperature.Result :=
        Temperature.Sandia_Module_Temperature
          (Poa => 0.0, Air => -20.0, Wind => 0.0, A => -3.47, B => -0.0594);
      Day    : constant Ricemath_Solar.Long_Float_Types.Result :=
        Ricemath_Solar.Time.Julian_Day (Year => 2000, Month => 1, Day => 1.5);
      Bad    : constant Ricemath_Solar.Long_Float_Types.Result :=
        Ricemath_Solar.Time.Julian_Day (Year => 2000, Month => 1, Day => 40.0);
   begin
      if Module.Ok then
         Put ("module temperature: " & Image (Module.Value));
      end if;
      if Day.Ok then
         Put ("julian day: " & Image (Day.Value));
      end if;
      if not Bad.Ok then
         Put (Ricemath_Solar.Display (Bad.Failure));
      end if;
   end Run;

end Example_Lines;
