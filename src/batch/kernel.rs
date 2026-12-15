//! Scalar lane dispatch. Each group holds at most 64 calls and uses no heap storage.

pub(super) fn run<I: Iterator>(mut lanes: I, mut scalar: impl FnMut(I::Item)) {
    loop {
        let mut count = 0;
        for lane in lanes.by_ref().take(64) {
            scalar(lane);
            count += 1;
        }
        if count < 64 {
            break;
        }
    }
}
