--  Optional uncertainty types. A Measured number is a Value and a Std_Dev.
--  The plain functions do not use this package. Std_Dev is in the unit of
--  Value. An Exact input has Std_Dev 0. Variance is the full sum of
--  g(i) g(j) u(i) u(j) r(i,j); r is the identity when no Correlation is given.

package Ricemath_Solar.Uncertain
  with SPARK_Mode => Off --  Bounded strings and error values.
is
   generic
      type Real is digits <>;
   package Generic_Measured is
      package Types is new Generic_Types (Real);

      type Measured is record
         Value   : Real := 0.0;
         Std_Dev : Real := 0.0;
      end record;

      function Exact (V : Real) return Measured
      is ((Value => V, Std_Dev => 0.0));

      type Real_Array is array (Positive range <>) of Real;
      type Correlation is array (Positive range <>, Positive range <>) of Real;
      No_Correlation : constant Correlation (1 .. 0, 1 .. 0) :=
        [others => [others => 0.0]];
      --  An empty Correlation is the identity.

      type Note_Kind is (None, Near_Limit, Unavailable);

      type Note is record
         Kind  : Note_Kind := None;
         Input : Natural := 0; --  position of the named input, 0 for none
         Name  : Texts.Bounded_String;
      end record;

      function Image (N : Note) return String;
      --  "" for None; "near_limit: input NAME is within two standard
      --  deviations of its limit"; "unavailable: ...".

      Unavailable_Output : exception;
      --  Raised when a value or std_dev of an unavailable output is read.

      type Output is private;
      function Value (O : Output) return Real;
      function Std_Dev (O : Output) return Real;
      function Note_Of (O : Output) return Note;
      function Gradient (O : Output; I : Positive) return Real;
      function Inputs (O : Output) return Natural;

      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Out_Value : Output;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  Support for the overloads of the function packages.
      function Check_Std_Dev (S : Real_Array) return Error;
      function Check_Correlation (R : Correlation; N : Natural) return Error;
      function Build
        (V, S, Lo, Hi, G : Real_Array;
         Names           : String;
         Nominal         : Real;
         R               : Correlation) return Output;
      function Seam_Note
        (O      : Output;
         Input  : Positive;
         Name   : String;
         Dec    : Real;
         Dec_Sd : Real) return Output;
      --  A corner seam: when |Dec| (the deciding quantity minus its
      --  threshold) is within two Dec_Sd, an output with no note gets a
      --  Near_Limit note that names the input.
      --  Names: the input names separated by a comma. Lo and Hi are the
      --  input limits; Real'First and Real'Last mean no limit.
   private
      type Output is record
         V    : Real := 0.0;
         S    : Real := 0.0;
         N    : Note;
         Cnt  : Natural := 0;
         Grad : Real_Array (1 .. 10) := [others => 0.0];
      end record;
   end Generic_Measured;
end Ricemath_Solar.Uncertain;
