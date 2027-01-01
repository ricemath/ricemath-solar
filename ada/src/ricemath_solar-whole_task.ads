--  Daily clear-sky integration, composed from the public solar models.

package Ricemath_Solar.Whole_Task
  with SPARK_Mode => Off --  Models use floating arithmetic and error strings.
is
   use Long_Float_Types;

   type Panel is record
      Tilt, Azimuth, Area_M2, Efficiency : Long_Float;
   end record;
   type Clear_Sky is record
      Linke_Turbidity, Albedo, Solar_Constant, Delta_T : Long_Float;
   end record;
   type Day_Record is record
      Beam, Sky_Diffuse, Ground_Reflected, Plane_Energy : Long_Float := 0.0;
      Horizontal_Energy, Peak_Irradiance, Peak_Hour     : Long_Float := 0.0;
      Sun_Hours, Output_Kwh                             : Long_Float := 0.0;
      Has_Peak_Hour                                     : Boolean := False;
   end record;
   type Day_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Day_Record;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Energies Wh/m2, peak W/m2, local hours, output kWh. Polar night
   --  has zero energies and Has_Peak_Hour False. Invalid inputs give Error.
   function Panel_Energy_Day
     (Year             : Integer;
      Month, Day       : Natural;
      Utc_Offset_Hours : Long_Float;
      Where            : Site;
      Surface          : Panel;
      Sky              : Clear_Sky;
      Steps            : Natural) return Day_Result;
end Ricemath_Solar.Whole_Task;
