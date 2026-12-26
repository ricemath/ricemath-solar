# DISC direct normal irradiance (Rust)

Source: E. L. Maxwell, SERI/TR-215-3087 (1987), eqs (3-3) and (3-8) to (3-17),
<https://docs.nlr.gov/docs/legosti/old/3087.pdf>, read on 2026-12-24.

Note on the source: in the scanned report the first constant of `Knc` is printed as 0.886, struck out
by hand and written as 0.866. The crate uses 0.866.

## Signatures (module `decomposition`, `T` is `f32` or `f64`)

```rust
pub fn airmass_kasten1966<T: Float>(zenith: T) -> Result<T, Error>
pub fn disc_kn<T: Float>(kt: T, airmass: T) -> Result<T, Error>
pub fn disc<T: Float>(ghi: T, zenith: T, i0_normal: T, airmass_absolute: T) -> Result<T, Error>
```

Units: `zenith` in degrees, `ghi` and `i0_normal` in W/m², result of `disc` in W/m², air mass and `kt`
dimensionless.

## Limits chosen

- Air mass above 12 is set to 12 (the fit covers 1 to 12).
- A negative `Kn` gives 0.
- `kt` above 1 is an error in `disc_kn`; `disc` sets `kt` to 1.
- `zenith` of 90 degrees or more is an error. `ghi = 0` gives 0.

## Step at Kt = 0.60

The low and high coefficient sets do not join exactly. The difference `Kn(low) - Kn(high)` at `kt = 0.60`
is about 0.0085 at air mass 1, 0.0022 at 2, -0.0016 at 5 and 0.0002 at 12. `tests/disc.rs` checks that the
step is below 0.02. `kt <= 0.60` uses the low set.

## Accuracy

Reference rows (`tools/oracle/gen_disc.py`, mpmath at 70 digits, and an independent numpy route) share no
code with the crate. `tests/disc.rs` replays them for `f64` and `f32`; the tolerance of each row is in
the fixture file. Both types compute in `f64` and round once.

## Left out, with the reason

- `_u` and `_propagate` versions: the fit is empirical with no stated input uncertainty and a step at
  `kt = 0.60`, so a first-order rule gives no trustworthy value. Not added.
- Bulk calls: the Go bulk table does not have the three functions yet.
- Cap of `In` by `ghi / cos z`: the report gives no rule. Not applied.

## Languages that have the functions now

Rust, the C library and the languages over it, Go, Ada, WebAssembly with JavaScript, and the Excel
add-in. Go and Ada are native ports of the Rust code. JavaScript calls the WebAssembly module as
`airmassKasten1966`, `discKn` and `disc`. Excel has `SOLAR.AIRMASS_KASTEN1966`, `SOLAR.DISC_KN` and
`SOLAR.DISC`. Each test replays `tests/data/disc.tsv` and `tests/data/disc_f32.tsv` (Go, Ada and
JavaScript; Excel uses the f64 file) and tests invalid input. Every language page has the three
functions.
