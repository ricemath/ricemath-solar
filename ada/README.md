# Solar for ada

The user guide is [docs/ada.md](../docs/ada.md).

## Bulk interface boundary

`call`: The native Ada API uses statically instantiated Generic_Models and typed Result records, not the C runtime function table. The numeric C dispatch ABI requires linking the C library, which this Ada project does not link; call the typed model in an Ada array loop.

`function_id`: The numeric identifiers belong to the C runtime dispatch table. Native Ada Generic_Models instances have typed subprograms and no shared C registry or C library linkage; select the subprogram by its Ada name.

`call_stats`: The C entry point consumes its runtime function identifier and a pointer-backed mutable rm_solar_bulk_stats record. Native Ada uses typed generic models without C registry linkage or the C statistics state ABI; compute statistics over the typed results.

`stats_merge`: The C merge consumes opaque running-summary state in rm_solar_bulk_stats, produced by C bulk calls. Native Ada models do not link that C state ABI; an Ada result record cannot be passed as a C running summary.

## Daily energy

`Ricemath_Solar.Whole_Task.Panel_Energy_Day` takes year, month, day, UTC offset hours, `Long_Float_Types.Site`, `Panel`, `Clear_Sky` and steps. It returns a `Day_Result`, with `Failure` on invalid input. Use years [-2000, 6000], a real day of the month, offset [-14, 14], and steps [24, 86400]. Panel tilt is [0, 180] degrees, azimuth [0, 360], area is positive m² and efficiency is (0, 1]. Sky inputs are turbidity (at least 1), albedo [0, 1], positive solar constant W/m² and delta T seconds.

The `Day_Record` contains beam, sky diffuse, ground reflected, plane and horizontal energies in Wh/m², peak irradiance in W/m², local peak hour, sun hours and output kWh. Polar night gives zero energy and `Has_Peak_Hour = False`. It composes the solar position, air mass, Ineichen-Perez, Hay-Davies, beam and ground models at step midpoints.
