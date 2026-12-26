//! The `_u` and `_f32_u` exports of the optional uncertainty header.
//!
//! Each real input of the plain call is a measured number (value and standard deviation), in plain
//! order; other arguments keep their place. The result is one measured output, or a structure with
//! one measured output per field. Each output has a note. Nothing is written unless the call
//! succeeds with at least one available output.
use super::propagate::{Layout, fault_of_uncertain, note_of};
use super::{Fault, RM_SOLAR_NO_VALUE, RM_SOLAR_NULL_POINTER, indexed_code};
use ricemath_solar as solar;
use ricemath_solar::Float;
use ricemath_solar::uncertain::{ComponentsU, Measured, Output, Uncertain, UncertainError};

/// Note kind of an unavailable output.
const UNAVAILABLE: i32 = 2;

/// A measured input: value and standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Meas<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

impl<T: Copy> From<Meas<T>> for Measured<T> {
    fn from(m: Meas<T>) -> Self {
        // SAFETY: `Meas<T>` and `Measured<T>` are both `repr(C)` with the same two fields of type
        // `T` in the same order, so they have the same layout. The shared type has no invariant in
        // its memory: the `_u` function checks the standard deviation, as before.
        unsafe { core::ptr::read((&raw const m).cast::<Self>()) }
    }
}

/// A measured output: value, standard deviation and note.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MOut<T> {
    /// The value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note (0 for nothing to report).
    pub note: i32,
}

/// Three measured outputs: global, direct and diffuse irradiance.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CompOut<T> {
    /// Global horizontal.
    pub ghi: MOut<T>,
    /// Direct normal.
    pub dni: MOut<T>,
    /// Diffuse horizontal.
    pub dhi: MOut<T>,
}

/// The three Perez parts: isotropic, circumsolar and horizon.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PerezOut<T> {
    /// Isotropic part.
    pub isotropic: MOut<T>,
    /// Circumsolar part.
    pub circumsolar: MOut<T>,
    /// Horizon-brightening part.
    pub horizon: MOut<T>,
}

/// Zenith and azimuth outputs.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnglesOut<T> {
    /// Zenith.
    pub zenith: MOut<T>,
    /// Azimuth.
    pub azimuth: MOut<T>,
}

/// Surface tilt and azimuth outputs.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SurfOut<T> {
    /// Surface tilt.
    pub surface_tilt: MOut<T>,
    /// Surface azimuth.
    pub surface_azimuth: MOut<T>,
}

fn one_out<T: Float>(o: &Output<T>, flat: &[&str]) -> MOut<T> {
    match o {
        Output::Available(u) => MOut {
            value: u.value,
            std_dev: u.std_dev,
            note: note_of(u.warning, flat),
        },
        Output::Unavailable { .. } => MOut {
            value: T::NAN,
            std_dev: T::NAN,
            note: UNAVAILABLE,
        },
    }
}

/// A result of a `_u` function that can be written to a C structure.
pub trait Packed<T: Float> {
    /// The C structure.
    type Out;
    /// Pack the result.
    ///
    /// # Errors
    /// Returns the reason when every output is unavailable.
    fn pack(&self, flat: &[&str]) -> Result<Self::Out, &'static str>;
}

fn none_available<T>(outs: &[&Output<T>]) -> Option<&'static str> {
    match outs.first() {
        Some(Output::Unavailable { reason })
            if outs.iter().all(|o| matches!(o, Output::Unavailable { .. })) =>
        {
            Some(reason)
        }
        _ => None,
    }
}

impl<T: Float> Packed<T> for Uncertain<T> {
    type Out = MOut<T>;
    fn pack(&self, flat: &[&str]) -> Result<MOut<T>, &'static str> {
        Ok(one_out(&Output::Available(*self), flat))
    }
}

impl<T: Float> Packed<T> for ComponentsU<T> {
    type Out = CompOut<T>;
    fn pack(&self, flat: &[&str]) -> Result<CompOut<T>, &'static str> {
        if let Some(r) = none_available(&[&self.ghi, &self.dni, &self.dhi]) {
            return Err(r);
        }
        Ok(CompOut {
            ghi: one_out(&self.ghi, flat),
            dni: one_out(&self.dni, flat),
            dhi: one_out(&self.dhi, flat),
        })
    }
}

impl Packed<f64> for solar::transposition::PerezComponentsU {
    type Out = PerezOut<f64>;
    fn pack(&self, flat: &[&str]) -> Result<PerezOut<f64>, &'static str> {
        if let Some(r) = none_available(&[&self.isotropic, &self.circumsolar, &self.horizon]) {
            return Err(r);
        }
        Ok(PerezOut {
            isotropic: one_out(&self.isotropic, flat),
            circumsolar: one_out(&self.circumsolar, flat),
            horizon: one_out(&self.horizon, flat),
        })
    }
}

impl<T: Float> Packed<T> for solar::position::AnglesU<T> {
    type Out = AnglesOut<T>;
    fn pack(&self, flat: &[&str]) -> Result<AnglesOut<T>, &'static str> {
        if let Some(r) = none_available(&[&self.zenith, &self.azimuth]) {
            return Err(r);
        }
        Ok(AnglesOut {
            zenith: one_out(&self.zenith, flat),
            azimuth: one_out(&self.azimuth, flat),
        })
    }
}

impl<T: Float> Packed<T> for solar::geometry::TrackerSurfaceU<T> {
    type Out = SurfOut<T>;
    fn pack(&self, flat: &[&str]) -> Result<SurfOut<T>, &'static str> {
        if let Some(r) = none_available(&[&self.surface_tilt, &self.surface_azimuth]) {
            return Err(r);
        }
        Ok(SurfOut {
            surface_tilt: one_out(&self.surface_tilt, flat),
            surface_azimuth: one_out(&self.surface_azimuth, flat),
        })
    }
}

/// Run one measured call and write the output last.
///
/// # Safety
/// A nonnull `out` is aligned and writable for one `O`.
pub(super) unsafe fn call_u<T, R, O>(
    flat: &'static [&'static str],
    names: &'static [&'static str],
    out: *mut O,
    f: impl FnOnce() -> Result<R, UncertainError>,
) -> Result<(), Fault>
where
    T: Float,
    R: Packed<T, Out = O>,
{
    if out.is_null() {
        return Err(Fault {
            code: indexed_code(RM_SOLAR_NULL_POINTER, names.len()),
            field: "out",
            reason: "the pointer is null",
        });
    }
    let layout = Layout {
        flat,
        plain: names,
        extras: 0,
    };
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).map_err(|_| Fault {
        code: super::RM_SOLAR_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let result = f();
    let r = result.map_err(|e| fault_of_uncertain(&e, &layout))?;
    let packed = r.pack(flat).map_err(|reason| Fault {
        code: RM_SOLAR_NO_VALUE,
        field: "",
        reason,
    })?;
    // SAFETY: `out` is nonnull and the caller keeps it writable for one item.
    unsafe { out.write(packed) };
    Ok(())
}

// Export invocations stay on one line for the C declaration generator.
macro_rules! measured {
    ($u:ident, $f:ident, $out:ident, $core:path, $($arg:ident),+ $(; $extra:ident)?) => {
        measured!(@one $u, f64, $out, $core, $($arg),+ $(; $extra)?);
        measured!(@one $f, f32, $out, $core, $($arg),+ $(; $extra)?);
    };
    (@f64 $u:ident, $out:ident, $core:path, $($arg:ident),+) => {
        measured!(@one $u, f64, $out, $core, $($arg),+);
    };
    (@one $name:ident, $t:ty, $out:ident, $core:path, $($arg:ident),+ $(; $extra:ident)?) => {
        /// Measured form of the plain call: each real input is a value and a standard deviation.
        /// # Safety
        /// A nonnull `out` must be aligned and writable for one result. `detail` is null or
        /// aligned and writable for one struct and does not overlap `out`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: Meas<$t>,)+ $($extra: i32,)? out: *mut $out<$t>, detail: *mut RmSolarErrorDetail) -> i32 {
            const NAMES: &[&str] = &[$(stringify!($arg),)+ $(stringify!($extra))?];
            // SAFETY: the caller keeps `out` valid as documented above.
            let r = unsafe { call_u::<$t, _, $out<$t>>(NAMES, NAMES, out, || $core($($arg.into()),+ $(, $extra != 0)?)) };
            crate::finish(r, detail)
        }
    };
}

pub mod exports;
pub mod spa;
