//! The bulk call of the compiled module: `call_batch(function, inputs, outputs, row_status)`.
//!
//! Every argument array is any object with the buffer protocol. The type of the numbers (f64 or
//! f32) is the type of the buffers. The function numbers and the row status codes are those of
//! `ricemath_solar::bulk`; each row is the plain function, so its sources are those of that
//! function. The call runs once for the whole array with the GIL released.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use ricemath_solar::bulk::{BulkError, call_batch as run64, call_batch_f32 as run32};
use ricemath_solar::bulk::{function_by_id, function_by_name};

/// The signature of the Rust bulk call for one float type.
type Batch<T> = fn(u32, &[&[T]], &mut [&mut [T]], &mut [i32]) -> Result<(), BulkError>;

/// The buffers of the inputs and of the results, when all have the item type `T`.
type Buffers<T> = (Vec<PyBuffer<T>>, Vec<PyBuffer<T>>);

/// The number of the function: a name of the table or a number.
fn function_id(function: &Bound<'_, PyAny>) -> PyResult<u32> {
    if let Ok(name) = function.extract::<String>() {
        return function_by_name(&name)
            .map(|f| f.id)
            .ok_or_else(|| PyValueError::new_err(format!("unknown function {name:?}")));
    }
    let id: u32 = function
        .extract()
        .map_err(|_| PyTypeError::new_err("function is a name or a number"))?;
    function_by_id(id)
        .map(|f| f.id)
        .ok_or_else(|| PyValueError::new_err(format!("unknown function {id}")))
}

/// Get the buffers of all arrays with the item type `T`, or `None` when one has another type.
fn buffers<T: Element>(
    inputs: &[Bound<'_, PyAny>],
    outputs: &[Bound<'_, PyAny>],
) -> Option<Buffers<T>> {
    let get = |a: &Bound<'_, PyAny>| PyBuffer::<T>::get(a).ok();
    let ins = inputs.iter().map(get).collect::<Option<Vec<_>>>()?;
    let outs = outputs.iter().map(get).collect::<Option<Vec<_>>>()?;
    Some((ins, outs))
}

/// Run the call for one float type.
fn run<T: Element + Copy + Default + Send + Sync>(
    py: Python<'_>,
    id: u32,
    (ins, outs): &Buffers<T>,
    status: &PyBuffer<i32>,
    batch: Batch<T>,
) -> PyResult<()> {
    if outs.iter().any(|b| b.readonly()) || status.readonly() {
        return Err(PyTypeError::new_err("a result buffer is read-only"));
    }
    let values = ins
        .iter()
        .map(|b| b.to_vec(py))
        .collect::<PyResult<Vec<_>>>()?;
    let mut results: Vec<Vec<T>> = outs
        .iter()
        .map(|b| vec![T::default(); b.item_count()])
        .collect();
    let mut codes = vec![0_i32; status.item_count()];
    py.detach(|| {
        let inputs: Vec<&[T]> = values.iter().map(Vec::as_slice).collect();
        let mut outputs: Vec<&mut [T]> = results.iter_mut().map(Vec::as_mut_slice).collect();
        batch(id, &inputs, &mut outputs, &mut codes)
    })
    .map_err(|e| PyValueError::new_err(e.to_string()))?;
    for (buffer, data) in outs.iter().zip(&results) {
        buffer.copy_from_slice(py, data)?;
    }
    status.copy_from_slice(py, &codes)
}

/// Run a function of the table on many rows. `inputs` and `outputs` are lists of buffers of
/// format `d` (or all of format `f`), `row_status` is a writable buffer of format `i`.
#[pyfunction]
fn call_batch(
    py: Python<'_>,
    function: &Bound<'_, PyAny>,
    inputs: &Bound<'_, PyAny>,
    outputs: &Bound<'_, PyAny>,
    row_status: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let id = function_id(function)?;
    let inputs: Vec<Bound<'_, PyAny>> = inputs.extract()?;
    let outputs: Vec<Bound<'_, PyAny>> = outputs.extract()?;
    // An empty buffer has no data pointer, and the buffer type refuses it: zero rows write nothing.
    let empty = |a: &Bound<'_, PyAny>| a.len().is_ok_and(|n| n == 0);
    if empty(row_status) && inputs.iter().chain(&outputs).all(empty) {
        return Ok(());
    }
    let status = PyBuffer::<i32>::get(row_status)
        .map_err(|_| PyTypeError::new_err("row_status needs a buffer of 32-bit integers"))?;
    if let Some(b) = buffers::<f64>(&inputs, &outputs) {
        run(py, id, &b, &status, run64)
    } else if let Some(b) = buffers::<f32>(&inputs, &outputs) {
        run(py, id, &b, &status, run32)
    } else {
        Err(PyTypeError::new_err(
            "the arrays need one item type: all float64 or all float32",
        ))
    }
}

/// Find the number of a function from its name.
#[pyfunction]
fn bulk_function_id(name: &str) -> PyResult<u32> {
    function_by_name(name)
        .map(|f| f.id)
        .ok_or_else(|| PyValueError::new_err(format!("unknown function {name:?}")))
}

/// Add the bulk functions to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(call_batch, m)?)?;
    m.add_function(wrap_pyfunction!(bulk_function_id, m)?)?;
    Ok(())
}
