//! Writes `ada/tests/data/libm_bits.tsv`: the bits of `libm::exp` and `libm::expf`
//! on a sweep of inputs (a formula, no typed result). Built outside the repository
//! against libm 0.2.16 (see Cargo.lock).
fn main() {
    println!("# function\tinput_bits\toutput_bits (hex)");
    for i in 0..=2000i32 {
        let x = f64::from(i - 1000) * 0.0905;
        println!("exp\t{:016x}\t{:016x}", x.to_bits(), libm::exp(x).to_bits());
        let f = (f64::from(i - 1000) * 0.0913) as f32;
        println!("expf\t{:08x}\t{:08x}", f.to_bits(), libm::expf(f).to_bits());
    }
    let edge = [0.0f64, -0.0, 1e-300, 709.78, 710.0, -745.0, -746.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN];
    for x in edge {
        println!("exp\t{:016x}\t{:016x}", x.to_bits(), libm::exp(x).to_bits());
        let f = x as f32;
        println!("expf\t{:08x}\t{:08x}", f.to_bits(), libm::expf(f).to_bits());
    }
}
