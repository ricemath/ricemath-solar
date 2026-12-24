//! scratch
use ricemath_solar_capi::measured::{MOut, Meas};
use ricemath_solar_capi::{self as c};
#[test]
fn show() {
    let m = |value, std_dev| Meas { value, std_dev };
    let mut p = 0.0_f64;
    let mut o = MOut {
        value: 0.0,
        std_dev: 0.0,
        note: 0,
    };
    let np = core::ptr::null_mut();
    unsafe {
        c::rm_solar_sandia_module_temperature(800.0, 25.0, 2.0, -3.56, -0.075, &raw mut p, np);
        println!("PLAIN {p:?}");
        let c1 = c::rm_solar_sandia_module_temperature_u(
            m(800.0, 5.0),
            m(25.0, 0.5),
            m(2.0, 0.0),
            m(-3.56, 0.0),
            m(-0.075, 0.0),
            &raw mut o,
            np,
        );
        println!("M {c1} {o:?}");
        let c1 = c::rm_solar_sandia_module_temperature_u(
            m(1.0, 10.0),
            m(25.0, 0.5),
            m(2.0, 0.0),
            m(-3.56, 0.0),
            m(-0.075, 0.0),
            &raw mut o,
            np,
        );
        println!("N {c1} {o:?}");
        println!(
            "T {:?}",
            core::ffi::CStr::from_ptr(c::rm_solar_note_text(o.note))
        );
    }
}
