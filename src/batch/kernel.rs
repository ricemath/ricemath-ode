//! Scalar dispatch in groups of at most 64 lanes, without heap storage.

pub(super) fn run<I: ExactSizeIterator>(mut lanes: I, mut scalar: impl FnMut(I::Item)) {
    while lanes.len() != 0 {
        lanes.by_ref().take(64).for_each(&mut scalar);
    }
}
