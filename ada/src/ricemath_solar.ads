with Ada.Strings.Bounded;

--  Solar position and irradiance functions. An error is a value, not an
--  exception. The texts are the Display texts of the Rust crate.

package Ricemath_Solar
  with SPARK_Mode => Off  --  Bounded strings are not in the SPARK subset.
is

   Version : constant String := "0.1.1";
   --  Equals the version of Cargo.toml.

   package Texts is new Ada.Strings.Bounded.Generic_Bounded_Length (Max => 96);

   type Error_Kind is (No_Error, Invalid_Input, No_Value);
   --  No_Error marks a result without an error.

   type Error (Kind : Error_Kind := No_Error) is record
      case Kind is
         when No_Error =>
            null;

         when Invalid_Input =>
            Name   : Texts.Bounded_String;
            Reason : Texts.Bounded_String;

         when No_Value =>
            No_Value_Reason : Texts.Bounded_String;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error;
   --  The Rust variant InvalidInput.

   function No_Value_Error (Reason : String) return Error;
   --  The Rust variant NoValue.

   function Display (E : Error) return String;
   --  The Rust Display text: "invalid input NAME: REASON" or
   --  "no value: REASON". An empty text for No_Error.

   --  The shared structs of src/types.rs and src/position.rs, and the result
   --  type. Instances: Float_Types and Long_Float_Types.
   generic
      type Real is digits <>;
   package Generic_Types is

      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Real := 0.0;

            when False =>
               Failure : Error;
         end case;
      end record;
      --  A value or an error.

      type Site is record
         Latitude               : Long_Float := 0.0;
         Longitude              : Long_Float := 0.0;
         Elevation              : Long_Float := 0.0;
         Pressure               : Long_Float := 0.0;
         Temperature            : Long_Float := 0.0;
         Atmospheric_Refraction : Long_Float := 0.0;
      end record;
      --  The solar position types hold Long_Float values only (Rust f64).

      type Geocentric is record
         Heliocentric_Longitude : Long_Float := 0.0;
         Heliocentric_Latitude  : Long_Float := 0.0;
         Radius_Vector          : Long_Float := 0.0;
         Nutation_Longitude     : Long_Float := 0.0;
         Nutation_Obliquity     : Long_Float := 0.0;
         True_Obliquity         : Long_Float := 0.0;
         Apparent_Longitude     : Long_Float := 0.0;
         Apparent_Sidereal_Time : Long_Float := 0.0;
         Right_Ascension        : Long_Float := 0.0;
         Declination            : Long_Float := 0.0;
         Equation_Of_Time       : Long_Float := 0.0;
      end record;

      type Topocentric is record
         Hour_Angle            : Long_Float := 0.0;
         Right_Ascension       : Long_Float := 0.0;
         Declination           : Long_Float := 0.0;
         Elevation_Uncorrected : Long_Float := 0.0;
         Elevation             : Long_Float := 0.0;
         Zenith                : Long_Float := 0.0;
         Azimuth               : Long_Float := 0.0;
      end record;

      type Sun_Times is record
         Transit : Long_Float := 0.0;
         Sunrise : Long_Float := 0.0;
         Sunset  : Long_Float := 0.0;
      end record;

      type Components is record
         Ghi : Real := 0.0;
         Dni : Real := 0.0;
         Dhi : Real := 0.0;
      end record;

      type Components_Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Components;

            when False =>
               Failure : Error;
         end case;
      end record;

      --  Shared input checks and finite-result conversion for model packages.
      function Finite (V : Real) return Boolean;
      function Check_Finite (Name : String; V : Real) return Error;
      function Check_Range (Name : String; V, Lo, Hi : Real) return Error;
      function Positive_Value (Name : String; V : Real) return Error;
      function "or" (Left, Right : Error) return Error;
      function Value (V : Real) return Result;

   end Generic_Types;

   package Float_Types is new Generic_Types (Real => Float);
   package Long_Float_Types is new Generic_Types (Real => Long_Float);

end Ricemath_Solar;
