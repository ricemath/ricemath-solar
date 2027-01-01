# Solar for excel

The user guide is [docs/excel.md](../docs/excel.md).

## Bulk interface boundary

`function_id`: C bulk function identifiers identify the native C runtime dispatch table. Office.js calls the WebAssembly named methods, whose dispatch identifiers are a separate ABI; a C identifier cannot select a worksheet function.

`call_stats`: The C call takes pointer arrays and a mutable rm_solar_bulk_stats record, including pointers to histogram bins and groups. Office.js custom functions exchange cell values and rectangular arrays, which cannot carry C pointers or a mutable native statistics record.

`stats_merge`: The C merge requires mutable pointer-backed statistics records and their opaque running-summary state. Worksheet values do not carry native pointers or mutable accumulator ownership; cell summaries alone cannot reconstruct that state.
