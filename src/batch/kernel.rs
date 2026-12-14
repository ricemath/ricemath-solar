//! Bounded stack storage for scalar lane evaluation.
use crate::{Error, Float};

pub(super) fn run<T: Float>(
    out: &mut [Result<T, Error>],
    mut lanes: impl Iterator<Item = Result<T, Error>>,
) {
    let mut scratch = [Ok(T::ZERO); 64];
    for chunk in out.chunks_mut(64) {
        for (slot, lane) in scratch.iter_mut().zip(lanes.by_ref().take(chunk.len())) {
            *slot = lane;
        }
        for (slot, &lane) in chunk.iter_mut().zip(&scratch) {
            *slot = lane;
        }
    }
}
