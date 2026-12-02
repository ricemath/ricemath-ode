// Package ode provides ordinary differential equation solver types, porting the
// Rust crate ricemath-ode in this repository. Time t and state y use the caller's
// units; the package is unit-neutral, as described in src/lib.rs.
package ode

// Version is the version of the corresponding Rust crate.
const Version = "0.1.0"

// Float is a floating-point state or time value.
type Float interface{ ~float32 | ~float64 }
