//! The public functions of the ctypes layer (`python/pyrmathode/_functions.py`), with the same
//! names, parameter names and f64 and f32 forms. Grouped by source module: `linalg`, then
//! `rosenbrock23`.
//!
//! A slice input is a list, a tuple or a buffer-protocol object (for example `array.array` or
//! `memoryview`). An output slice that is a list or a writable buffer gets the new values, as the
//! ctypes layer updates a list in place. Pure math runs with the GIL released. A callback gets
//! `t`, a tuple of `y` and one list per output; it writes into the lists. The first callback
//! exception is raised after the call, and the outputs of a failed or later call are NaN, as in
//! the ctypes layer. Errors carry the C argument names of the C function, so the status and the
//! position are those of a C call.

use core::cell::RefCell;

use pyo3::buffer::{Element, PyBuffer};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use ricemath_ode::{Error, Float, Options, Stats, linalg, rosenbrock23 as rb};

use crate::error_of;

/// A value that crosses the Python boundary: a float of either precision, or a pivot index.
trait Item: Element + Copy + Send + Sync {
    /// Converts one Python value.
    fn get(value: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// Makes the Python value (a float for both precisions, an int for an index).
    fn put(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>>;
}

/// Implements [`Item`] through the pyo3 conversions of a Rust type and its Python form.
macro_rules! item {
    ($($t:ty => $wide:ty),*) => {$(
        impl Item for $t {
            fn get(value: &Bound<'_, PyAny>) -> PyResult<Self> {
                value.extract::<$t>()
            }
            fn put(self, py: Python<'_>) -> PyResult<Bound<'_, PyAny>> {
                Ok(<$wide>::from(self).into_pyobject(py)?.into_any())
            }
        }
    )*};
}
item!(f64 => f64, f32 => f64, usize => usize);

/// A float precision of the solvers.
trait Real: Item + Float {}
impl Real for f64 {}
impl Real for f32 {}

/// Copies a list, a tuple or a buffer-protocol object into a vector.
fn read<T: Item>(value: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        value.try_iter()?.map(|v| T::get(&v?)).collect()
    } else {
        PyBuffer::<T>::get(value)?.to_vec(value.py())
    }
}

/// Writes the values back into a list or a buffer; a tuple keeps its values.
fn write<T: Item>(value: &Bound<'_, PyAny>, data: &[T]) -> PyResult<()> {
    let py = value.py();
    if let Ok(list) = value.cast::<PyList>() {
        for (i, v) in data.iter().enumerate() {
            list.set_item(i, v.put(py)?)?;
        }
        Ok(())
    } else if value.is_instance_of::<PyTuple>() {
        Ok(())
    } else {
        PyBuffer::<T>::get(value)?.copy_from_slice(py, data)
    }
}

/// The Python value of a result.
fn give<T: Item>(py: Python<'_>, value: T) -> PyResult<Py<PyAny>> {
    Ok(value.put(py)?.unbind())
}

/// The core result of a call, with the C argument names for the error position.
fn check<T: Float, V>(py: Python<'_>, result: Result<V, Error<T>>, inputs: &[&str]) -> PyResult<V> {
    result.map_err(|error| error_of(py, &error, inputs))
}

/// The core options of an options object (`rm_ode_options`, or any object with its fields).
fn options<T: Real>(value: &Bound<'_, PyAny>) -> PyResult<Options<T>> {
    let mut out = Options::default();
    out.rtol = T::get(&value.getattr("rtol")?)?;
    out.atol = T::get(&value.getattr("atol")?)?;
    out.first_step = T::get(&value.getattr("first_step")?)?;
    out.max_step = T::get(&value.getattr("max_step")?)?;
    out.max_steps = value.getattr("max_steps")?.extract()?;
    Ok(out)
}

/// The statistics as an object with the fields of `rm_ode_stats`.
fn stats(py: Python<'_>, s: &Stats) -> PyResult<Py<PyAny>> {
    let fields = PyDict::new(py);
    fields.set_item("steps", s.steps)?;
    fields.set_item("accepted", s.accepted)?;
    fields.set_item("rejected", s.rejected)?;
    fields.set_item("evaluations", s.evaluations)?;
    fields.set_item("jacobians", s.jacobians)?;
    let namespace = py.import("types")?.getattr("SimpleNamespace")?;
    Ok(namespace.call((), Some(&fields))?.unbind())
}

/// The Python callbacks of one call and the first exception that they raised.
struct Calls<'py> {
    /// The interpreter.
    py: Python<'py>,
    /// The first callback exception.
    failure: RefCell<Option<PyErr>>,
}

impl<'py> Calls<'py> {
    /// A call with no failure yet.
    fn new(py: Python<'py>) -> Self {
        Self {
            py,
            failure: RefCell::new(None),
        }
    }

    /// Calls `fun(t, y, *outputs)`; after a failure, the outputs are NaN.
    fn call<T: Real>(&self, fun: &Bound<'py, PyAny>, t: T, y: &[T], outputs: &mut [&mut [T]]) {
        if self.failure.borrow().is_none() {
            match self.try_call(fun, t, y, outputs) {
                Ok(()) => return,
                Err(error) => *self.failure.borrow_mut() = Some(error),
            }
        }
        for output in outputs.iter_mut() {
            output.fill(T::NAN);
        }
    }

    /// One callback: the outputs go in as lists and come back from them.
    fn try_call<T: Real>(
        &self,
        fun: &Bound<'py, PyAny>,
        t: T,
        y: &[T],
        outputs: &mut [&mut [T]],
    ) -> PyResult<()> {
        let py = self.py;
        let ys: Vec<_> = y.iter().map(|v| v.put(py)).collect::<PyResult<_>>()?;
        let mut args = vec![t.put(py)?, PyTuple::new(py, ys)?.into_any()];
        let mut lists = Vec::new();
        for output in outputs.iter() {
            let values: Vec<_> = output.iter().map(|v| v.put(py)).collect::<PyResult<_>>()?;
            let list = PyList::new(py, values)?;
            args.push(list.clone().into_any());
            lists.push(list);
        }
        fun.call1(PyTuple::new(py, args)?)?;
        for (output, list) in outputs.iter_mut().zip(lists) {
            for (slot, value) in output.iter_mut().zip(list.iter()) {
                *slot = T::get(&value)?;
            }
        }
        Ok(())
    }

    /// Raises the first callback exception, else gives the core result.
    fn finish<T: Float, V>(self, result: Result<V, Error<T>>, inputs: &[&str]) -> PyResult<V> {
        match self.failure.into_inner() {
            Some(error) => Err(error),
            None => check(self.py, result, inputs),
        }
    }
}

// --- linalg -------------------------------------------------------------------------------

/// `lu_factor(a, n, pivots)`.
fn lu_factor_any<T: Real>(
    a: &Bound<'_, PyAny>,
    n: usize,
    pivots: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = a.py();
    let (mut m, mut p) = (read::<T>(a)?, read::<usize>(pivots)?);
    let result = py.detach(|| linalg::lu_factor(&mut m, n, &mut p));
    write(a, &m)?;
    write(pivots, &p)?;
    check(py, result, &["a", "a_len", "n", "pivots", "pivots_len"])?;
    Ok(py.None())
}

/// `lu_solve(a, n, pivots, b)`.
fn lu_solve_any<T: Real>(
    a: &Bound<'_, PyAny>,
    n: usize,
    pivots: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = a.py();
    let (m, p, mut x) = (read::<T>(a)?, read::<usize>(pivots)?, read::<T>(b)?);
    let result = py.detach(|| linalg::lu_solve(&m, n, &p, &mut x));
    write(b, &x)?;
    check(
        py,
        result,
        &["a", "a_len", "n", "pivots", "pivots_len", "b", "b_len"],
    )?;
    Ok(py.None())
}

/// `band_lu_factor(ab, n, kl, ku, pivots)`.
fn band_lu_factor_any<T: Real>(
    ab: &Bound<'_, PyAny>,
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = ab.py();
    let (mut m, mut p) = (read::<T>(ab)?, read::<usize>(pivots)?);
    let result = py.detach(|| linalg::band_lu_factor(&mut m, n, kl, ku, &mut p));
    write(ab, &m)?;
    write(pivots, &p)?;
    let inputs = ["ab", "ab_len", "n", "kl", "ku", "pivots", "pivots_len"];
    check(py, result, &inputs)?;
    Ok(py.None())
}

/// `band_lu_solve(ab, n, kl, ku, pivots, b)`.
fn band_lu_solve_any<T: Real>(
    ab: &Bound<'_, PyAny>,
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = ab.py();
    let (m, p, mut x) = (read::<T>(ab)?, read::<usize>(pivots)?, read::<T>(b)?);
    let result = py.detach(|| linalg::band_lu_solve(&m, n, kl, ku, &p, &mut x));
    write(b, &x)?;
    let inputs = [
        "ab",
        "ab_len",
        "n",
        "kl",
        "ku",
        "pivots",
        "pivots_len",
        "b",
        "b_len",
    ];
    check(py, result, &inputs)?;
    Ok(py.None())
}

/// `lu_det(a, n, pivots)`.
fn lu_det_any<T: Real>(
    a: &Bound<'_, PyAny>,
    n: usize,
    pivots: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = a.py();
    let (m, p) = (read::<T>(a)?, read::<usize>(pivots)?);
    let result = py.detach(|| linalg::lu_det(&m, n, &p));
    give(
        py,
        check(
            py,
            result,
            &["a", "a_len", "n", "pivots", "pivots_len", "out"],
        )?,
    )
}

/// `lu_solve_transpose(a, n, pivots, b)`.
fn lu_solve_transpose_any<T: Real>(
    a: &Bound<'_, PyAny>,
    n: usize,
    pivots: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = a.py();
    let (m, p, mut x) = (read::<T>(a)?, read::<usize>(pivots)?, read::<T>(b)?);
    let result = py.detach(|| linalg::lu_solve_transpose(&m, n, &p, &mut x));
    write(b, &x)?;
    check(
        py,
        result,
        &["a", "a_len", "n", "pivots", "pivots_len", "b", "b_len"],
    )?;
    Ok(py.None())
}

/// `band_lu_det(ab, n, kl, ku, pivots)`.
fn band_lu_det_any<T: Real>(
    ab: &Bound<'_, PyAny>,
    n: usize,
    kl: usize,
    ku: usize,
    pivots: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = ab.py();
    let (m, p) = (read::<T>(ab)?, read::<usize>(pivots)?);
    let result = py.detach(|| linalg::band_lu_det(&m, n, kl, ku, &p));
    let inputs = [
        "ab",
        "ab_len",
        "n",
        "kl",
        "ku",
        "pivots",
        "pivots_len",
        "out",
    ];
    give(py, check(py, result, &inputs)?)
}

/// `matrix_norm1(a, n)`.
fn matrix_norm1_any<T: Real>(a: &Bound<'_, PyAny>, n: usize) -> PyResult<Py<PyAny>> {
    let py = a.py();
    let m = read::<T>(a)?;
    let result = py.detach(|| linalg::matrix_norm1(&m, n));
    give(py, check(py, result, &["a", "a_len", "n", "out"])?)
}

/// `lu_rcond1(a, n, pivots, anorm, work)`.
fn lu_rcond1_any<T: Real>(
    a: &Bound<'_, PyAny>,
    n: usize,
    pivots: &Bound<'_, PyAny>,
    anorm: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = a.py();
    let (m, p, norm, mut w) = (
        read::<T>(a)?,
        read::<usize>(pivots)?,
        T::get(anorm)?,
        read::<T>(work)?,
    );
    let result = py.detach(|| linalg::lu_rcond1(&m, n, &p, norm, &mut w));
    write(work, &w)?;
    let inputs = [
        "a",
        "a_len",
        "n",
        "pivots",
        "pivots_len",
        "anorm",
        "work",
        "work_len",
        "out",
    ];
    give(py, check(py, result, &inputs)?)
}

/// `band_len(n, kl, ku)` of the ctypes layer (f64).
#[pyfunction]
#[pyo3(signature = (n, kl, ku))]
fn band_len(n: usize, kl: usize, ku: usize) -> usize {
    linalg::band_len(n, kl, ku)
}

/// `band_len_f32(n, kl, ku)` of the ctypes layer (f32).
#[pyfunction]
#[pyo3(signature = (n, kl, ku))]
fn band_len_f32(n: usize, kl: usize, ku: usize) -> usize {
    linalg::band_len(n, kl, ku)
}

/// Default options as an object with the same fields as the C options structure.
fn default_options_any<T: Real>(py: Python<'_>) -> PyResult<Py<PyAny>> {
    let opts = Options::<T>::default();
    let fields = PyDict::new(py);
    fields.set_item("rtol", opts.rtol.put(py)?)?;
    fields.set_item("atol", opts.atol.put(py)?)?;
    fields.set_item("first_step", opts.first_step.put(py)?)?;
    fields.set_item("max_step", opts.max_step.put(py)?)?;
    fields.set_item("max_steps", opts.max_steps)?;
    Ok(py
        .import("types")?
        .getattr("SimpleNamespace")?
        .call((), Some(&fields))?
        .unbind())
}

/// Returns the default f64 options.
#[pyfunction]
fn default_options(py: Python<'_>) -> PyResult<Py<PyAny>> {
    default_options_any::<f64>(py)
}

/// Returns the default f32 options.
#[pyfunction]
fn default_options_f32(py: Python<'_>) -> PyResult<Py<PyAny>> {
    default_options_any::<f32>(py)
}

/// Validates an object with options fields, preserving the C argument and detail.
fn validate_options_any<T: Real>(options: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    check(
        options.py(),
        self::options::<T>(options)?.validate(),
        &["options"],
    )?;
    Ok(options.py().None())
}

/// Computes the norm with one rounding per operation of the selected precision.
fn error_norm_any<T: Real>(
    err: &Bound<'_, PyAny>,
    y0: &Bound<'_, PyAny>,
    y1: &Bound<'_, PyAny>,
    atol: &Bound<'_, PyAny>,
    rtol: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = err.py();
    let (err, y0, y1) = (read::<T>(err)?, read::<T>(y0)?, read::<T>(y1)?);
    if err.len() != y0.len() || err.len() != y1.len() {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "error_norm inputs must have equal lengths",
        ));
    }
    let (atol, rtol) = (T::get(atol)?, T::get(rtol)?);
    give(
        py,
        py.detach(|| ricemath_ode::error_norm(&err, &y0, &y1, atol, rtol)),
    )
}

/// Returns the stage count, rejecting unknown method codes as the C library does.
#[pyfunction]
fn method_stages(py: Python<'_>, method: i32) -> PyResult<usize> {
    check(
        py,
        ricemath_ode_capi::method_stages(method),
        &["method", "out"],
    )
}

/// Returns the explicit solver workspace length.
#[pyfunction]
fn work_len(stages: usize, n: usize) -> usize {
    ricemath_ode::work_len(stages, n)
}

/// Returns the Richardson solver workspace length.
#[pyfunction]
fn richardson_work_len(stages: usize, n: usize) -> usize {
    ricemath_ode::richardson_work_len(stages, n)
}

/// Returns the linked core version.
#[pyfunction]
fn version() -> &'static str {
    ricemath_ode::VERSION
}

// --- rosenbrock23 -------------------------------------------------------------------------

/// `rosenbrock23_work_len(n)` of the ctypes layer (f64).
#[pyfunction]
#[pyo3(signature = (n))]
fn rosenbrock23_work_len(n: usize) -> usize {
    rb::rosenbrock23_work_len(n)
}

/// `rosenbrock23_work_len_f32(n)` of the ctypes layer (f32).
#[pyfunction]
#[pyo3(signature = (n))]
fn rosenbrock23_work_len_f32(n: usize) -> usize {
    rb::rosenbrock23_work_len(n)
}

/// `rosenbrock23_fd_work_len(n)` of the ctypes layer (f64).
#[pyfunction]
#[pyo3(signature = (n))]
fn rosenbrock23_fd_work_len(n: usize) -> usize {
    rb::rosenbrock23_fd_work_len(n)
}

/// `rosenbrock23_fd_work_len_f32(n)` of the ctypes layer (f32).
#[pyfunction]
#[pyo3(signature = (n))]
fn rosenbrock23_fd_work_len_f32(n: usize) -> usize {
    rb::rosenbrock23_fd_work_len(n)
}

/// Adds the length functions, which take no slice and have no error.
fn lengths(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(band_len, module)?)?;
    module.add_function(wrap_pyfunction!(band_len_f32, module)?)?;
    module.add_function(wrap_pyfunction!(rosenbrock23_work_len, module)?)?;
    module.add_function(wrap_pyfunction!(rosenbrock23_work_len_f32, module)?)?;
    module.add_function(wrap_pyfunction!(rosenbrock23_fd_work_len, module)?)?;
    module.add_function(wrap_pyfunction!(rosenbrock23_fd_work_len_f32, module)?)
}

/// `fd_jacobian(f, t, y, f0, jy, jt, work)`.
fn fd_jacobian_any<T: Real>(
    f: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    f0: &Bound<'_, PyAny>,
    jy: &Bound<'_, PyAny>,
    jt: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = f.py();
    let (t, ys, f0s) = (T::get(t)?, read::<T>(y)?, read::<T>(f0)?);
    let (mut jys, mut jts, mut w) = (read::<T>(jy)?, read::<T>(jt)?, read::<T>(work)?);
    let calls = Calls::new(py);
    let mut rhs = |s: T, v: &[T], dv: &mut [T]| calls.call(f, s, v, &mut [dv]);
    let result = rb::fd_jacobian(&mut rhs, t, &ys, &f0s, &mut jys, &mut jts, &mut w);
    write(jy, &jys)?;
    write(jt, &jts)?;
    write(work, &w)?;
    let inputs = [
        "f", "ctx", "t", "y", "n", "f0", "f0_len", "jy", "jy_len", "jt", "jt_len", "work",
        "work_len",
    ];
    calls.finish(result, &inputs)?;
    Ok(py.None())
}

/// `rosenbrock23_step(f, jac, t, h, y, out, work, pivots)`.
fn rosenbrock23_step_any<T: Real>(
    f: &Bound<'_, PyAny>,
    jac: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
    h: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    pivots: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = f.py();
    let (t, h, ys) = (T::get(t)?, T::get(h)?, read::<T>(y)?);
    let (mut o, mut w, mut p) = (read::<T>(out)?, read::<T>(work)?, read::<usize>(pivots)?);
    let calls = Calls::new(py);
    let mut rhs = |s: T, v: &[T], dv: &mut [T]| calls.call(f, s, v, &mut [dv]);
    let mut jacobian = |s: T, v: &[T], a: &mut [T], b: &mut [T]| calls.call(jac, s, v, &mut [a, b]);
    let result = rb::rosenbrock23_step(&mut rhs, &mut jacobian, t, h, &ys, &mut o, &mut w, &mut p);
    write(out, &o)?;
    write(work, &w)?;
    write(pivots, &p)?;
    let inputs = [
        "f",
        "jac",
        "ctx",
        "t",
        "h",
        "y",
        "n",
        "out",
        "out_len",
        "work",
        "work_len",
        "pivots",
        "pivots_len",
    ];
    calls.finish(result, &inputs)?;
    Ok(py.None())
}

/// `rosenbrock23(f, jac, t0, t1, y, options, work, pivots)`.
fn rosenbrock23_any<T: Real>(
    f: &Bound<'_, PyAny>,
    jac: &Bound<'_, PyAny>,
    t0: &Bound<'_, PyAny>,
    t1: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    options: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    pivots: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = f.py();
    let (t0, t1, opts) = (T::get(t0)?, T::get(t1)?, self::options::<T>(options)?);
    let (mut ys, mut w, mut p) = (read::<T>(y)?, read::<T>(work)?, read::<usize>(pivots)?);
    let calls = Calls::new(py);
    let rhs = |s: T, v: &[T], dv: &mut [T]| calls.call(f, s, v, &mut [dv]);
    let jacobian = |s: T, v: &[T], a: &mut [T], b: &mut [T]| calls.call(jac, s, v, &mut [a, b]);
    let result = rb::rosenbrock23(rhs, jacobian, t0, t1, &mut ys, &opts, &mut w, &mut p);
    write(y, &ys)?;
    write(work, &w)?;
    write(pivots, &p)?;
    let inputs = [
        "f",
        "jac",
        "ctx",
        "t0",
        "t1",
        "y",
        "n",
        "options",
        "work",
        "work_len",
        "pivots",
        "pivots_len",
        "out",
    ];
    stats(py, &calls.finish(result, &inputs)?)
}

/// `rosenbrock23_fd(f, t0, t1, y, options, work, pivots)`.
fn rosenbrock23_fd_any<T: Real>(
    f: &Bound<'_, PyAny>,
    t0: &Bound<'_, PyAny>,
    t1: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    options: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
    pivots: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let py = f.py();
    let (t0, t1, opts) = (T::get(t0)?, T::get(t1)?, self::options::<T>(options)?);
    let (mut ys, mut w, mut p) = (read::<T>(y)?, read::<T>(work)?, read::<usize>(pivots)?);
    let calls = Calls::new(py);
    let rhs = |s: T, v: &[T], dv: &mut [T]| calls.call(f, s, v, &mut [dv]);
    let result = rb::rosenbrock23_fd(rhs, t0, t1, &mut ys, &opts, &mut w, &mut p);
    write(y, &ys)?;
    write(work, &w)?;
    write(pivots, &p)?;
    let inputs = [
        "f",
        "ctx",
        "t0",
        "t1",
        "y",
        "n",
        "options",
        "work",
        "work_len",
        "pivots",
        "pivots_len",
        "out",
    ];
    stats(py, &calls.finish(result, &inputs)?)
}

/// Makes the f64 and f32 Python functions of each generic function above, and `add`.
macro_rules! export {
    ($($imp:ident => $f64:ident, $f32:ident ($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {
        $(
            #[doc = concat!("`", stringify!($f64), "` of the ctypes layer (f64).")]
            #[pyfunction]
            #[pyo3(signature = ($($arg),*))]
            fn $f64($($arg: $ty),*) -> PyResult<$ret> {
                $imp::<f64>($($arg),*)
            }
            #[doc = concat!("`", stringify!($f32), "` of the ctypes layer (f32).")]
            #[pyfunction]
            #[pyo3(signature = ($($arg),*))]
            fn $f32($($arg: $ty),*) -> PyResult<$ret> {
                $imp::<f32>($($arg),*)
            }
        )*
        /// Adds every public function, in the order of `SIGNATURES` of `_functions.py`.
        pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
            lengths(module)?;
            module.add_function(wrap_pyfunction!(default_options, module)?)?;
            module.add_function(wrap_pyfunction!(default_options_f32, module)?)?;
            module.add_function(wrap_pyfunction!(method_stages, module)?)?;
            module.add_function(wrap_pyfunction!(work_len, module)?)?;
            module.add_function(wrap_pyfunction!(richardson_work_len, module)?)?;
            module.add_function(wrap_pyfunction!(version, module)?)?;
            $(
                module.add_function(wrap_pyfunction!($f64, module)?)?;
                module.add_function(wrap_pyfunction!($f32, module)?)?;
            )*
            Ok(())
        }
    };
}

/// A Python object argument.
type Obj<'a, 'py> = &'a Bound<'py, PyAny>;

export! {
    validate_options_any => validate_options, validate_options_f32 (options: Obj<'_, '_>) -> Py<PyAny>;
    error_norm_any => error_norm, error_norm_f32 (err: Obj<'_, '_>, y0: Obj<'_, '_>, y1: Obj<'_, '_>, atol: Obj<'_, '_>, rtol: Obj<'_, '_>) -> Py<PyAny>;
    lu_factor_any => lu_factor, lu_factor_f32 (a: Obj<'_, '_>, n: usize, pivots: Obj<'_, '_>) -> Py<PyAny>;
    lu_solve_any => lu_solve, lu_solve_f32 (a: Obj<'_, '_>, n: usize, pivots: Obj<'_, '_>, b: Obj<'_, '_>) -> Py<PyAny>;
    band_lu_factor_any => band_lu_factor, band_lu_factor_f32 (ab: Obj<'_, '_>, n: usize, kl: usize, ku: usize, pivots: Obj<'_, '_>) -> Py<PyAny>;
    band_lu_solve_any => band_lu_solve, band_lu_solve_f32 (ab: Obj<'_, '_>, n: usize, kl: usize, ku: usize, pivots: Obj<'_, '_>, b: Obj<'_, '_>) -> Py<PyAny>;
    lu_det_any => lu_det, lu_det_f32 (a: Obj<'_, '_>, n: usize, pivots: Obj<'_, '_>) -> Py<PyAny>;
    lu_solve_transpose_any => lu_solve_transpose, lu_solve_transpose_f32 (a: Obj<'_, '_>, n: usize, pivots: Obj<'_, '_>, b: Obj<'_, '_>) -> Py<PyAny>;
    band_lu_det_any => band_lu_det, band_lu_det_f32 (ab: Obj<'_, '_>, n: usize, kl: usize, ku: usize, pivots: Obj<'_, '_>) -> Py<PyAny>;
    matrix_norm1_any => matrix_norm1, matrix_norm1_f32 (a: Obj<'_, '_>, n: usize) -> Py<PyAny>;
    lu_rcond1_any => lu_rcond1, lu_rcond1_f32 (a: Obj<'_, '_>, n: usize, pivots: Obj<'_, '_>, anorm: Obj<'_, '_>, work: Obj<'_, '_>) -> Py<PyAny>;
    fd_jacobian_any => fd_jacobian, fd_jacobian_f32 (f: Obj<'_, '_>, t: Obj<'_, '_>, y: Obj<'_, '_>, f0: Obj<'_, '_>, jy: Obj<'_, '_>, jt: Obj<'_, '_>, work: Obj<'_, '_>) -> Py<PyAny>;
    rosenbrock23_step_any => rosenbrock23_step, rosenbrock23_step_f32 (f: Obj<'_, '_>, jac: Obj<'_, '_>, t: Obj<'_, '_>, h: Obj<'_, '_>, y: Obj<'_, '_>, out: Obj<'_, '_>, work: Obj<'_, '_>, pivots: Obj<'_, '_>) -> Py<PyAny>;
    rosenbrock23_any => rosenbrock23, rosenbrock23_f32 (f: Obj<'_, '_>, jac: Obj<'_, '_>, t0: Obj<'_, '_>, t1: Obj<'_, '_>, y: Obj<'_, '_>, options: Obj<'_, '_>, work: Obj<'_, '_>, pivots: Obj<'_, '_>) -> Py<PyAny>;
    rosenbrock23_fd_any => rosenbrock23_fd, rosenbrock23_fd_f32 (f: Obj<'_, '_>, t0: Obj<'_, '_>, t1: Obj<'_, '_>, y: Obj<'_, '_>, options: Obj<'_, '_>, work: Obj<'_, '_>, pivots: Obj<'_, '_>) -> Py<PyAny>;
}
