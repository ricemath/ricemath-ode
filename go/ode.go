package ode

// Version is the version of the corresponding Rust crate.
const Version = "0.1.1"

// Float is a floating-point state or time value.
type Float interface{ ~float32 | ~float64 }
