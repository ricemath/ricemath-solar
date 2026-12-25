with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Solar.Uncertain
  with SPARK_Mode => Off --  Bounded strings and error values.
is
   package body Generic_Measured is
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

      function Image (N : Note) return String
      is (case N.Kind is
            when None        => "",
            when Near_Limit  =>
              "near_limit: input "
              & Texts.To_String (N.Name)
              & " is within two standard deviations of its limit",
            when Unavailable =>
              "unavailable: the output is not available near a jump");

      function Value (O : Output) return Real is
      begin
         if O.N.Kind = Unavailable then
            raise Unavailable_Output;
         end if;
         return O.V;
      end Value;

      function Std_Dev (O : Output) return Real is
      begin
         if O.N.Kind = Unavailable then
            raise Unavailable_Output;
         end if;
         return O.S;
      end Std_Dev;

      function Note_Of (O : Output) return Note
      is (O.N);
      function Gradient (O : Output; I : Positive) return Real
      is (O.Grad (I));
      function Inputs (O : Output) return Natural
      is (O.Cnt);

      function Check_Std_Dev (S : Real_Array) return Error is
      begin
         for X of S loop
            if not (X >= 0.0 and then X <= Real'Last) then
               return Invalid ("std_dev", "must be finite and not negative");
            end if;
         end loop;
         return (Kind => No_Error);
      end Check_Std_Dev;

      function Check_Correlation (R : Correlation; N : Natural) return Error is
      begin
         if R'Length (1) = 0 and then R'Length (2) = 0 then
            return (Kind => No_Error);
         end if;
         if R'Length (1) /= N or else R'Length (2) /= N then
            return Invalid ("corr", "must be n by n");
         end if;
         for I in R'Range (1) loop
            for J in R'Range (2) loop
               declare
                  X : constant Real := R (I, J);
                  T : constant Real :=
                    R
                      (J - R'First (2) + R'First (1),
                       I - R'First (1) + R'First (2));
               begin
                  if not (X >= -1.0 and then X <= 1.0) or else X /= T then
                     return
                       Invalid
                         ("corr", "must be symmetric with entries in [-1,1]");
                  end if;
                  if I - R'First (1) = J - R'First (2) and then X /= 1.0 then
                     return Invalid ("corr", "diagonal must be 1");
                  end if;
               end;
            end loop;
         end loop;
         return (Kind => No_Error);
      end Check_Correlation;

      function Name_At (Names : String; K : Positive) return String;
      function Name_At (Names : String; K : Positive) return String is
         First : Positive := Names'First;
         Count : Positive := 1;
      begin
         for I in Names'Range loop
            if Names (I) = ',' then
               if Count = K then
                  return Names (First .. I - 1);
               end if;
               Count := Count + 1;
               First := I + 1;
            end if;
         end loop;
         return Names (First .. Names'Last);
      end Name_At;

      function Build
        (V, S, Lo, Hi, G : Real_Array;
         Names           : String;
         Nominal         : Real;
         R               : Correlation) return Output
      is
         N   : constant Natural := V'Length;
         Var : Real := 0.0;
         O   : Output;
         U   : Real;
      begin
         O.Cnt := N;
         O.V := Nominal;
         for I in 1 .. N loop
            O.Grad (I) := G (G'First + I - 1);
         end loop;
         for I in 1 .. N loop
            for J in 1 .. N loop
               declare
                  Rij : constant Real :=
                    (if R'Length (1) = 0
                     then (if I = J then 1.0 else 0.0)
                     else R (R'First (1) + I - 1, R'First (2) + J - 1));
               begin
                  Var :=
                    Var
                    + G (G'First + I - 1)
                      * G (G'First + J - 1)
                      * S (S'First + I - 1)
                      * S (S'First + J - 1)
                      * Rij;
               end;
            end loop;
         end loop;
         U := Fn.Sqrt (Real'Max (Var, 0.0));
         O.S := U;
         for I in 1 .. N loop
            declare
               X  : constant Real := V (V'First + I - 1);
               D  : constant Real := 2.0 * S (S'First + I - 1);
               L  : constant Real := Lo (Lo'First + I - 1);
               H  : constant Real := Hi (Hi'First + I - 1);
               Nm : constant String := Name_At (Names, I);
            begin
               if O.N.Kind = None
                 and then D > 0.0
                 and then ((L > Real'First and then X - D < L)
                           or else (H < Real'Last and then X + D > H))
               then
                  O.N :=
                    (Kind  => Near_Limit,
                     Input => I,
                     Name  => Texts.To_Bounded_String (Nm));
               end if;
            end;
         end loop;
         return O;
      end Build;

      function Seam_Note
        (O      : Output;
         Input  : Positive;
         Name   : String;
         Dec    : Real;
         Dec_Sd : Real) return Output
      is
         R : Output := O;
      begin
         if R.N.Kind = None
           and then Dec_Sd > 0.0
           and then abs Dec <= 2.0 * Dec_Sd
         then
            R.N :=
              (Kind  => Near_Limit,
               Input => Input,
               Name  => Texts.To_Bounded_String (Name));
         end if;
         return R;
      end Seam_Note;
   end Generic_Measured;
end Ricemath_Solar.Uncertain;
