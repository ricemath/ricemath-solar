//! Prints the DISC example values used in the docs.
use ricemath_solar::decomposition::{airmass_kasten1966, disc, disc_kn};

fn main() {
    println!("{:?}", airmass_kasten1966(0.0_f64));
    println!("{:?}", disc_kn(0.5_f64, 1.5));
    println!("{:?}", disc(600.0_f64, 40.0, 1361.0, 1.3));
}
