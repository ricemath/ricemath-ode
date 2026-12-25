//! The pyo3 extension module `pyrmathode._native_pyo3`.
//!
//! This part holds the exception classes of `python/pyrmathode/_errors.py` (the same names, bases,
//! fields and status numbers) and the conversion of a core error to the class that the ctypes
//! layer raises for the same C status. The conversion goes through the C library crate
//! (`fault_of`, then `Fault::detail`), so the status code, the field, the reason and the numeric
//! fields are the ones that a C call gives. The public functions are in `functions.rs`.

mod functions;
mod keep;

use core::ffi::c_char;

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyBytes, PyDict, PyList, PyTuple, PyType};
use ricemath_ode::{Error, Float};
use ricemath_ode_capi::{
    RM_ODE_DETAIL_EXPECTED, RM_ODE_DETAIL_EXPECTED_VALUE, RM_ODE_DETAIL_FOUND,
    RM_ODE_DETAIL_FOUND_VALUE, RM_ODE_DETAIL_INDEX, RmOdeErrorDetail, fault_of,
};

/// The module name that the classes report in `__module__`.
const MODULE: &str = "pyrmathode._native_pyo3";

/// The subclass names, in the order of the C error kinds 1 to 8 (as `NAMES` of `_errors.py`).
const NAMES: [&str; 8] = [
    "InvalidInputError",
    "StepSizeTooSmallError",
    "TooManyStepsError",
    "NonFiniteValueError",
    "SingularMatrixError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The class objects: `OdeError` first, then the subclasses of the kinds 1 to 8.
static CLASSES: PyOnceLock<Py<PyList>> = PyOnceLock::new();

/// Makes `OdeError` and its eight subclasses with the bases of `_errors.py`.
fn make_classes(py: Python<'_>) -> PyResult<Py<PyList>> {
    let type_of = py.get_type::<PyType>();
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item(
        "__doc__",
        "A native failure, with only numeric fields marked present by C.",
    )?;
    let base = type_of.call1((
        "OdeError",
        PyTuple::new(py, [py.get_type::<PyException>()])?,
        namespace,
    ))?;
    let classes = PyList::new(py, [&base])?;
    for (kind, name) in (1_u8..).zip(NAMES) {
        // Kinds 1 (invalid input) and 6 (null pointer) are value errors, as in `_errors.py`.
        let second = if matches!(kind, 1 | 6) {
            py.get_type::<PyValueError>()
        } else {
            py.get_type::<PyArithmeticError>()
        };
        let namespace = PyDict::new(py);
        namespace.set_item("__module__", MODULE)?;
        namespace.set_item("__doc__", format!("C error kind {kind}."))?;
        let bases = PyTuple::new(py, [base.clone(), second.into_any()])?;
        classes.append(type_of.call1((name, bases, namespace))?)?;
    }
    Ok(classes.unbind())
}

/// The class list, made once per process.
fn classes(py: Python<'_>) -> PyResult<&Bound<'_, PyList>> {
    CLASSES
        .get_or_try_init(py, || make_classes(py))
        .map(|classes| classes.bind(py))
}

/// The name of the error kind of a status, as `rm_ode_error_kind_name` of the C library gives it
/// (the parity test compares the two for every kind).
fn kind_name(code: i32) -> String {
    match code & 255 {
        0 => "ok",
        1 => "invalid_input",
        2 => "step_size_too_small",
        3 => "too_many_steps",
        4 => "non_finite_value",
        5 => "singular_matrix",
        6 => "null_pointer",
        7 => "panic",
        8 => "unknown_error",
        _ => "unknown",
    }
    .to_owned()
}

/// The UTF-8 text of a NUL-terminated C character array.
fn text(chars: &[c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A C character array of the given text, cut at a character boundary and NUL-terminated.
fn chars<const N: usize>(value: &str) -> [c_char; N] {
    let mut out = [0; N];
    let mut len = value.len().min(N.saturating_sub(1));
    while !value.is_char_boundary(len) {
        len -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(value.bytes().take(len)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    out
}

/// Builds the exception of a C error detail, as `OdeError.__init__` and `check` of `_errors.py`
/// do: the class of the kind, the message, and only the numeric fields marked present.
fn error_from_detail(py: Python<'_>, detail: &RmOdeErrorDetail) -> PyResult<PyErr> {
    let code = detail.code;
    let kind = code & 255;
    let slot = if (1..=8).contains(&kind) {
        usize::try_from(kind)?
    } else {
        0
    };
    let class = classes(py)?.get_item(slot)?;
    let (kind_name, name, reason) = (kind_name(code), text(&detail.field), text(&detail.reason));
    let error = class.call1((format!("{kind_name}: {name}: {reason}"),))?;
    error.setattr("status", code)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", kind_name)?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    error.setattr("position", (code >= 256).then(|| (code >> 8) - 1))?;
    let set = detail.set;
    if set & RM_ODE_DETAIL_EXPECTED != 0 {
        error.setattr("expected", detail.expected)?;
    }
    if set & RM_ODE_DETAIL_FOUND != 0 {
        error.setattr("found", detail.found)?;
    }
    if set & RM_ODE_DETAIL_INDEX != 0 {
        error.setattr("index", detail.index)?;
    }
    if set & RM_ODE_DETAIL_EXPECTED_VALUE != 0 {
        error.setattr("expected_value", detail.expected_value)?;
    }
    if set & RM_ODE_DETAIL_FOUND_VALUE != 0 {
        error.setattr("found_value", detail.found_value)?;
    }
    Ok(PyErr::from_value(error))
}

/// The exception of a core error; `inputs` are the C argument names of the call, which give the
/// position in the status code. The public functions raise through this.
fn error_of<T: Float>(py: Python<'_>, error: &Error<T>, inputs: &[&str]) -> PyErr {
    error_from_detail(py, &fault_of(error, inputs).detail()).unwrap_or_else(|failure| failure)
}

/// The C argument names of `rm_ode_solve`, for the position of an invalid input.
const SOLVE_INPUTS: [&str; 8] = ["method", "f", "ctx", "t0", "t1", "y", "n", "options"];

/// The core errors of the test hooks: one or more of each kind that the core crate returns.
fn core_cases() -> [Error<f64>; 7] {
    [
        Error::InvalidInput {
            name: "t1",
            reason: "must be finite",
        },
        Error::InvalidInput {
            name: "rtol",
            reason: "must be positive",
        },
        Error::InvalidInput {
            name: "work",
            reason: "is too short",
        },
        Error::StepSizeTooSmall { t: 2.0, h: 1e-300 },
        Error::TooManySteps { t: 1.5 },
        Error::NonFiniteValue { t: 0.25 },
        Error::SingularMatrix { column: 3 },
    ]
}

/// The core error of a test case.
fn core_case(case: usize) -> PyResult<Error<f64>> {
    core_cases()
        .get(case)
        .copied()
        .ok_or_else(|| PyValueError::new_err("no such test case"))
}

/// Test hook: the number of core error cases.
#[pyfunction]
#[pyo3(name = "testing_core_error_count")]
fn core_error_count() -> usize {
    core_cases().len()
}

/// Test hook: the C error detail of a core error case, with the field names of the ctypes
/// structure `rm_ode_error_detail`.
#[pyfunction]
#[pyo3(name = "testing_core_error_detail")]
fn core_error_detail(py: Python<'_>, case: usize) -> PyResult<Bound<'_, PyDict>> {
    let d = fault_of(&core_case(case)?, &SOLVE_INPUTS).detail();
    let out = PyDict::new(py);
    out.set_item("code", d.code)?;
    out.set_item("set", d.set)?;
    out.set_item("expected", d.expected)?;
    out.set_item("found", d.found)?;
    out.set_item("index", d.index)?;
    out.set_item("expected_value", d.expected_value)?;
    out.set_item("found_value", d.found_value)?;
    out.set_item("field", PyBytes::new(py, text(&d.field).as_bytes()))?;
    out.set_item("reason", PyBytes::new(py, text(&d.reason).as_bytes()))?;
    Ok(out)
}

/// Test hook: raises the exception of a core error case.
#[pyfunction]
#[pyo3(name = "testing_raise_core_error")]
fn raise_core_error(py: Python<'_>, case: usize) -> PyResult<()> {
    Err(error_of(py, &core_case(case)?, &SOLVE_INPUTS))
}

/// Test hook: raises the exception of a status with no numeric field (for the C statuses that
/// have no core error: null pointer, panic, unknown).
#[pyfunction]
#[pyo3(name = "testing_raise_status")]
fn raise_status(py: Python<'_>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    let detail = RmOdeErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: chars(field),
        reason: chars(reason),
    };
    Err(error_from_detail(py, &detail)?)
}

/// The module: `OdeError`, the eight subclasses, `NAMES`, `ERRORS`, the test hooks and the
/// public functions of the ctypes layer.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let errors = PyList::empty(py);
    for (slot, class) in classes(py)?.iter().enumerate() {
        let name: String = class.getattr("__name__")?.extract()?;
        module.add(name.as_str(), &class)?;
        if slot > 0 {
            errors.append(class)?;
        }
    }
    module.add("NAMES", PyTuple::new(py, NAMES)?)?;
    module.add("ERRORS", errors)?;
    module.add_function(wrap_pyfunction!(core_error_count, module)?)?;
    module.add_function(wrap_pyfunction!(core_error_detail, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    functions::add(module)
}
