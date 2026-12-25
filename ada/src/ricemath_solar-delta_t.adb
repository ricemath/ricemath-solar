with Ricemath_Solar.Dual;

package body Ricemath_Solar.Delta_T
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   pragma Suppress (Validity_Check); --  Handle IEEE inputs.
   pragma Suppress (Range_Check); --  Overflow is returned as No_Value.

   package D is new Ricemath_Solar.Dual.Generic_Dual (Long_Float);
   use type D.Dual;

   type Coeffs is array (Positive range <>) of Long_Float;
   type Edge_Array is array (1 .. 14) of Long_Float;
   Edges : constant Edge_Array :=
     [-500.0,
      500.0,
      1600.0,
      1700.0,
      1800.0,
      1860.0,
      1900.0,
      1920.0,
      1941.0,
      1961.0,
      1986.0,
      2005.0,
      2050.0,
      2150.0];

   function Horner (T : D.Dual; C : Coeffs) return D.Dual;
   function Horner (T : D.Dual; C : Coeffs) return D.Dual is
      Acc : D.Dual := D.Const (0.0);
   begin
      for I in reverse C'Range loop
         Acc := Acc * T + D.Const (C (I));
      end loop;
      return Acc;
   end Horner;

   function Parabola (Y : D.Dual) return D.Dual;
   function Parabola (Y : D.Dual) return D.Dual is
      U : constant D.Dual := (Y - D.Const (1820.0)) / D.Const (100.0);
   begin
      return D.Scale (U * U, 32.0) - D.Const (20.0);
   end Parabola;

   --  The polynomial piece I (0 to 14) of the year Y.
   function Piece (I : Natural; Y : D.Dual) return D.Dual;
   function Piece (I : Natural; Y : D.Dual) return D.Dual is
      function At_Y (V : Long_Float) return D.Dual
      is (Y - D.Const (V));
      C100 : constant D.Dual := D.Const (100.0);
      T    : D.Dual;
   begin
      case I is
         when 0      =>
            return Parabola (Y);

         when 1      =>
            return
              Horner
                (Y / C100,
                 [10_583.6,
                  -1014.41,
                  33.783_11,
                  -5.952_053,
                  -0.179_845_2,
                  0.022_174_192,
                  0.009_031_652_1]);

         when 2      =>
            return
              Horner
                (At_Y (1000.0) / C100,
                 [1574.2,
                  -556.01,
                  71.234_72,
                  0.319_781,
                  -0.850_346_3,
                  -0.005_050_998,
                  0.008_357_207_3]);

         when 3      =>
            T := At_Y (1600.0);
            return
              Horner (T, [120.0, -0.9808, -0.015_32])
              + T * T * T / D.Const (7129.0);

         when 4      =>
            T := At_Y (1700.0);
            return
              Horner (T, [8.83, 0.1603, -0.005_928_5, 0.000_133_36])
              - (T * T) * (T * T) / D.Const (1_174_000.0);

         when 5      =>
            return
              Horner
                (At_Y (1800.0),
                 [13.72,
                  -0.332_447,
                  0.006_861_2,
                  0.004_111_6,
                  -0.000_374_36,
                  0.000_012_127_2,
                  -0.000_000_169_9,
                  0.000_000_000_875]);

         when 6      =>
            T := At_Y (1860.0);
            return
              Horner
                (T, [7.62, 0.5737, -0.251_754, 0.016_806_68, -0.000_447_362_4])
              + (T * T) * (T * T) * T / D.Const (233_174.0);

         when 7      =>
            return
              Horner
                (At_Y (1900.0),
                 [-2.79, 1.494_119, -0.059_893_9, 0.006_196_6, -0.000_197]);

         when 8      =>
            return
              Horner
                (At_Y (1920.0), [21.20, 0.844_93, -0.076_100, 0.002_093_6]);

         when 9      =>
            T := At_Y (1950.0);
            return
              Horner (T, [29.07, 0.407])
              - T * T / D.Const (233.0)
              + T * T * T / D.Const (2547.0);

         when 10     =>
            T := At_Y (1975.0);
            return
              Horner (T, [45.45, 1.067])
              - T * T / D.Const (260.0)
              - T * T * T / D.Const (718.0);

         when 11     =>
            return
              Horner
                (At_Y (2000.0),
                 [63.86,
                  0.3345,
                  -0.060_374,
                  0.001_727_5,
                  0.000_651_814,
                  0.000_023_735_99]);

         when 12     =>
            return Horner (At_Y (2000.0), [62.92, 0.322_17, 0.005_589]);

         when 13     =>
            return Parabola (Y) - D.Const (0.5628) * (D.Const (2150.0) - Y);

         when others =>
            return Parabola (Y);
      end case;
   end Piece;

   --  The index of the piece that holds the year: the number of edges at or
   --  below it.
   function Index (Y : Long_Float) return Natural;
   function Index (Y : Long_Float) return Natural is
      N : Natural := 0;
   begin
      for E of Edges loop
         if Y >= E then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Index;

   function Delta_T (Year : Long_Float) return Result is
      E : constant Error := Check_Range ("year", Year, -2000.0, 6000.0);
   begin
      if E.Kind /= No_Error then
         return (False, E);
      end if;
      return Value (Piece (Index (Year), D.Const (Year)).V);
   end Delta_T;

   function Delta_T
     (Year : Measured; R : Correlation := M.No_Correlation)
      return Measured_Result
   is
      use M;
      Plain : constant Long_Float_Types.Result := Delta_T (Year.Value);
      E     : constant Error :=
        Check_Std_Dev ([Year.Std_Dev]) or Check_Correlation (R, 1);
      Out_D : constant D.Dual :=
        Piece (Index (Year.Value), D.Var (Year.Value, 1));
      Gr    : constant D.Grad := D.Gradient (Out_D, 1);
      Near  : Long_Float := Year.Value - Edges (1);
   begin
      if E.Kind /= No_Error then
         return (Ok => False, Failure => E);
      elsif not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      for Edge of Edges loop
         if abs (Year.Value - Edge) < abs Near then
            Near := Year.Value - Edge;
         end if;
      end loop;
      declare
         O : constant Output :=
           Build
             ([Year.Value],
              [Year.Std_Dev],
              [-2000.0],
              [6000.0],
              [Gr (1)],
              "year",
              Plain.Value,
              R);
      begin
         return
           (Ok        => True,
            Out_Value => Seam_Note (O, 1, "year", Near, Year.Std_Dev));
      end;
   end Delta_T;
end Ricemath_Solar.Delta_T;
