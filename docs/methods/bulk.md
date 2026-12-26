# Methods: bulk table and kernel switch

These are helpers of this library. No publication gives them, and no physical result depends on them.

## function_by_id

**What it calculates.** The entry of the bulk function table with a given number, or none.

**Equation.** None.

**Steps the code does.** Search the static table `FUNCTIONS` in order for the first entry whose `id` equals the number. Return it, or `None`.

**Valid range and errors.** Any `u32`; an unknown number gives `None`.

**Source.** A definition of a table lookup.

## function_by_name

**What it calculates.** The entry of the bulk function table with a given name, or none.

**Equation.** None.

**Steps the code does.** Search `FUNCTIONS` in order for the first entry whose `name` equals the text. Return it, or `None`.

**Valid range and errors.** Any text; an unknown name gives `None`.

**Source.** A definition of a table lookup.

## call_batch

**What it calculates.** One function of the table on many rows in `f64`. Each row has the bits of the plain function.

**Equation.** None; the function of the table is the one that the row names.

**Steps the code does.** Find the entry by number (else `BulkError::UnknownFunction`). Check that the counts and lengths of the input, output and status slices fit the entry (`check_call`; on a fault nothing is written). Run the `f64` function of the entry over the rows. A row that fails gets NaN and a status code (1 for invalid input, 2 for no value; 0 for success).

**Valid range and errors.** A `BulkError` for an unknown function or a wrong shape.

**Source.** A definition of a loop over the plain functions.

## call_batch_f32

**What it calculates.** The same as `call_batch`, with `f32` data.

**Equation.** None.

**Steps the code does.** As `call_batch`, but the `f32` function of the entry runs.

**Valid range and errors.** As `call_batch`.

**Source.** A definition of a loop over the plain functions.

## force_scalar_kernel

**What it calculates.** Nothing. It sets a flag (for tests) that makes the batch functions use the scalar kernel.

**Equation.** None.

**Steps the code does.** Store the argument in a thread-local flag. `crate::simd::available()` reads it: when it is true, no vector kernel runs. It exists only with the feature `std`, and it is hidden from the documentation.

**Valid range and errors.** It cannot fail. Each lane of a vector kernel has the bits of the scalar function, so no result changes.

**Source.** A definition of a test switch.
