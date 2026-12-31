# Solar for ada

The user guide is [docs/ada.md](../docs/ada.md).

## Bulk interface boundary

`call`: The native Ada API uses statically instantiated Generic_Models and typed Result records, not the C runtime function table. The numeric C dispatch ABI requires linking the C library, which this Ada project does not link; call the typed model in an Ada array loop.

`function_id`: The numeric identifiers belong to the C runtime dispatch table. Native Ada Generic_Models instances have typed subprograms and no shared C registry or C library linkage; select the subprogram by its Ada name.

`call_stats`: The C entry point consumes its runtime function identifier and a pointer-backed mutable rm_solar_bulk_stats record. Native Ada uses typed generic models without C registry linkage or the C statistics state ABI; compute statistics over the typed results.

`stats_merge`: The C merge consumes opaque running-summary state in rm_solar_bulk_stats, produced by C bulk calls. Native Ada models do not link that C state ABI; an Ada result record cannot be passed as a C running summary.
