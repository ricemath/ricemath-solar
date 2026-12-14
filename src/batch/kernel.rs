//! Bounded stack storage for scalar lane evaluation.
use super::BatchError;
use crate::{Error, Float};

pub(super) fn run<T: Float, const N: usize>(
    inputs: [(&'static str, &[T]); N],
    out: &mut [Result<T, Error>],
    scalar: impl Fn([T; N]) -> Result<T, Error>,
) -> Result<(), BatchError> {
    let expected = inputs.first().map_or(0, |(_, a)| a.len());
    for (name, actual) in inputs
        .iter()
        .map(|&(name, a)| (name, a.len()))
        .chain(core::iter::once(("out", out.len())))
    {
        if actual != expected {
            return Err(BatchError {
                name,
                expected,
                actual,
            });
        }
    }
    let mut lanes = inputs.map(|(_, a)| a.iter().copied());
    let mut scratch = [Ok(T::ZERO); 64];
    for chunk in out.chunks_mut(64) {
        for slot in scratch.iter_mut().take(chunk.len()) {
            // Validated lengths ensure that every iterator has a value here.
            *slot = scalar(lanes.each_mut().map(|lane| lane.next().unwrap_or(T::ZERO)));
        }
        chunk.copy_from_slice(scratch.get(..chunk.len()).unwrap_or_default());
    }
    Ok(())
}
