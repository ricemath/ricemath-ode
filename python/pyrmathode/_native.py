"""C ABI mirrors and loader; no package installation or compiler required."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path
from typing import Any, cast


class LibraryNotFoundError(OSError):
    """Neither configured nor repository library could be loaded."""


def load() -> c.CDLL:
    """Load the override, the wheel library, the repository library or the pyo3 module file."""
    if sys.platform == "win32":
        name = "ricemath_ode_capi.dll"
    else:
        name = "libricemath_ode_capi" + (".dylib" if sys.platform == "darwin" else ".so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / name
    fallback = here.parents[1] / "target/release" / name
    override = os.environ.get("RICEMATH_ODE_LIB")
    module_file = None
    if override is not None:
        candidates = [override]
    else:
        candidates = [str(p) for p in (bundled, fallback) if p.is_file()] or [str(fallback)]
        # Last place: the file of the pyo3 module (found without an import). A source package
        # builds no separate C library; the module file exports the C functions.
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
        if spec is not None and spec.origin:
            module_file = spec.origin
            candidates.append(module_file)
    errors = []
    for path in candidates:
        try:
            return c.CDLL(path)
        except OSError as exc:
            errors.append(f"{path}: {exc}")
    message = (
        f"RICEMATH_ODE_LIB={override!r}; wheel library={bundled}; "
        f"repository library={fallback}; pyo3 module file={module_file}: {'; '.join(errors)}"
    )
    raise LibraryNotFoundError(message)


TYPES = {
    "double": c.c_double,
    "float": c.c_float,
    "int32_t": c.c_int32,
    "uint32_t": c.c_uint32,
    "uint8_t": c.c_uint8,
    "uint64_t": c.c_uint64,
    "size_t": c.c_size_t,
    "char": c.c_char,
    "void": None,
}


def kind(text: str) -> type:
    """Resolve a C declarator to a ctypes kind."""
    text = text.replace("const ", "").strip()
    if text == "void *":
        return c.c_void_p
    if text == "char *":
        return c.c_char_p
    return c.POINTER(kind(text[:-1])) if text.endswith("*") else TYPES[text]


def array_of(element: type, length: int) -> type:
    """Return the ctypes array type of ``length`` elements (ctypes overloads ``*``)."""
    untyped: Any = element
    return cast("type", untyped * length)


def field(text: str) -> tuple[str, type]:
    """Split a C field or parameter declarator."""
    match = text.rsplit(" ", 1)
    typename, name = match
    while name.startswith("*"):
        typename += " *"
        name = name[1:]
    if "[" in name:
        name, length = name[:-1].split("[")
        return name, array_of(kind(typename), int(length))
    return name, kind(typename)


for (
    _line
) in """rm_ode_options:double rtol,double atol,double first_step,double max_step,uint32_t max_steps
rm_ode_options_f32:float rtol,float atol,float first_step,float max_step,uint32_t max_steps
rm_ode_stats:uint32_t steps,uint32_t accepted,uint32_t rejected,uint32_t evaluations,\
uint32_t jacobians
rm_ode_event:double t,int32_t found,rm_ode_stats stats
rm_ode_event_f32:float t,int32_t found,rm_ode_stats stats
rm_ode_accepted:double t0,double t1,const double *y0,const double *y1,const double *f0,\
const double *f1,size_t n
rm_ode_accepted_f32:float t0,float t1,const float *y0,const float *y1,const float *f0,\
const float *f1,size_t n
rm_ode_error_detail:int32_t code,uint32_t set,uint64_t expected,uint64_t found,uint64_t index,\
double expected_value,double found_value,char field[32],char reason[128]""".splitlines():
    _name, _body = _line.split(":")
    TYPES[_name] = type(_name, (c.Structure,), {"_fields_": [field(v) for v in _body.split(",")]})
for _line in """rm_ode_rhs:void:double t, const double *y, double *dy, size_t n, void *ctx
rm_ode_rhs_f32:void:float t, const float *y, float *dy, size_t n, void *ctx
rm_ode_jac:void:double t, const double *y, double *dfdy, double *dfdt, size_t n, void *ctx
rm_ode_jac_f32:void:float t, const float *y, float *dfdy, float *dfdt, size_t n, void *ctx
rm_ode_jacobian:void:double t, const double *y, double *dfdy, size_t n, void *ctx
rm_ode_jacobian_f32:void:float t, const float *y, float *dfdy, size_t n, void *ctx
rm_ode_radau_observer:void:double t0, double t1, const double *y0, const double *z, size_t n,\
 void *ctx
rm_ode_radau_observer_f32:void:float t0, float t1, const float *y0, const float *z, size_t n,\
 void *ctx
rm_ode_bdf_observer:void:double t0, double t1, size_t order, const double *d, size_t n, void *ctx
rm_ode_bdf_observer_f32:void:float t0, float t1, size_t order, const float *d, size_t n,\
 void *ctx
rm_ode_residual:void:double t, const double *y, const double *yp, double *out, size_t n, void *ctx
rm_ode_residual_f32:void:float t, const float *y, const float *yp, float *out, size_t n, void *ctx
rm_ode_dae_jacobian:void:double t, const double *y, const double *yp, double c, double *out,\
 size_t n, void *ctx
rm_ode_dae_jacobian_f32:void:float t, const float *y, const float *yp, float c, float *out,\
 size_t n, void *ctx
rm_ode_event_fn:double:double t, const double *y, size_t n, void *ctx
rm_ode_event_fn_f32:float:float t, const float *y, size_t n, void *ctx
rm_ode_observer:int32_t:const rm_ode_accepted *step, void *ctx
rm_ode_observer_f32:int32_t:const rm_ode_accepted_f32 *step, void *ctx""".splitlines():
    _name, _ret, _args = _line.split(":")
    TYPES[_name] = c.CFUNCTYPE(kind(_ret), *(field(v)[1] for v in _args.split(",")))
PROTOTYPES = []
LIB = load()
for _line in """rm_ode_default_options:int32_t:rm_ode_options *out, rm_ode_error_detail *detail
rm_ode_default_options_f32:int32_t:rm_ode_options_f32 *out, rm_ode_error_detail *detail
rm_ode_validate_options:int32_t:const rm_ode_options *options, rm_ode_error_detail *detail
rm_ode_validate_options_f32:int32_t:const rm_ode_options_f32 *options, rm_ode_error_detail *detail
rm_ode_method_stages:int32_t:int32_t method, size_t *out, rm_ode_error_detail *detail
rm_ode_work_len:int32_t:size_t stages, size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_rosenbrock23_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_error_norm:int32_t:const double *err, const double *y0, const double *y1, size_t n,\
 double atol, double rtol, double *out, rm_ode_error_detail *detail
rm_ode_error_norm_f32:int32_t:const float *err, const float *y0, const float *y1, size_t n,\
 float atol, float rtol, float *out, rm_ode_error_detail *detail
rm_ode_hermite:int32_t:const rm_ode_accepted *step, double t, double *out, size_t out_len,\
 rm_ode_error_detail *detail
rm_ode_hermite_f32:int32_t:const rm_ode_accepted_f32 *step, float t, float *out, size_t out_len,\
 rm_ode_error_detail *detail
rm_ode_lu_factor:int32_t:double *a, size_t a_len, size_t n, size_t *pivots, size_t pivots_len,\
 rm_ode_error_detail *detail
rm_ode_lu_solve:int32_t:const double *a, size_t a_len, size_t n, const size_t *pivots,\
 size_t pivots_len, double *b, size_t b_len, rm_ode_error_detail *detail
rm_ode_step:int32_t:int32_t method, rm_ode_rhs f, void *ctx, double t, double h,\
 const double *y, size_t n, double *k, size_t k_len, double *y_new, double *err,\
 rm_ode_error_detail *detail
rm_ode_initial_step:int32_t:rm_ode_rhs f, void *ctx, double t0, double t1, const double *y,\
 const double *f0, size_t n, uint32_t q, const rm_ode_options *options, double *work,\
 size_t work_len, double *out, rm_ode_error_detail *detail
rm_ode_solve:int32_t:int32_t method, rm_ode_rhs f, void *ctx, double t0, double t1, double *y,\
 size_t n, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_solve_with:int32_t:int32_t method, rm_ode_rhs f, rm_ode_observer observe, void *ctx,\
 double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work,\
 size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_solve_fixed:int32_t:int32_t method, rm_ode_rhs f, void *ctx, double t0, double t1,\
 uint32_t steps, double *y, size_t n, double *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_lu_factor_f32:int32_t:float *a, size_t a_len, size_t n, size_t *pivots,\
 size_t pivots_len, rm_ode_error_detail *detail
rm_ode_lu_solve_f32:int32_t:const float *a, size_t a_len, size_t n, const size_t *pivots,\
 size_t pivots_len, float *b, size_t b_len, rm_ode_error_detail *detail
rm_ode_step_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, void *ctx, float t, float h,\
 const float *y, size_t n, float *k, size_t k_len, float *y_new, float *err,\
 rm_ode_error_detail *detail
rm_ode_initial_step_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t0, float t1, const float *y,\
 const float *f0, size_t n, uint32_t q, const rm_ode_options_f32 *options, float *work,\
 size_t work_len, float *out, rm_ode_error_detail *detail
rm_ode_solve_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float t1,\
 float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len,\
 rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_solve_with_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, rm_ode_observer_f32 observe,\
 void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options,\
 float *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_solve_fixed_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float t1,\
 uint32_t steps, float *y, size_t n, float *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_solve_dense:int32_t:int32_t method, rm_ode_rhs f, void *ctx, double t0, double *y,\
 size_t n, const double *t_out, size_t t_out_len, double *y_out, size_t y_out_len,\
 const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_solve_event:int32_t:int32_t method, rm_ode_rhs f, rm_ode_event_fn g, void *ctx,\
 double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work,\
 size_t work_len, rm_ode_event *out, rm_ode_error_detail *detail
rm_ode_rosenbrock23_step:int32_t:rm_ode_rhs f, rm_ode_jac jac, void *ctx, double t, double h,\
 const double *y, size_t n, double *out, size_t out_len, double *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail
rm_ode_rosenbrock23:int32_t:rm_ode_rhs f, rm_ode_jac jac, void *ctx, double t0, double t1,\
 double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_solve_dense_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0, float *y,\
 size_t n, const float *t_out, size_t t_out_len, float *y_out, size_t y_out_len,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_solve_event_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, rm_ode_event_fn_f32 g,\
 void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options,\
 float *work, size_t work_len, rm_ode_event_f32 *out, rm_ode_error_detail *detail
rm_ode_rosenbrock23_step_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jac_f32 jac, void *ctx, float t,\
 float h, const float *y, size_t n, float *out, size_t out_len, float *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail
rm_ode_rosenbrock23_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jac_f32 jac, void *ctx, float t0,\
 float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_solve_integral:int32_t:int32_t method, rm_ode_rhs f, void *ctx, double t0, double t1,\
 double *y, size_t n, double *integral, size_t integral_len, const rm_ode_options *options,\
 double *work, size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_solve_event_dir:int32_t:int32_t method, rm_ode_rhs f, rm_ode_event_fn g, void *ctx,\
 double t0, double t1, double *y, size_t n, const rm_ode_options *options, int32_t direction,\
 double *work, size_t work_len, rm_ode_event *out, rm_ode_error_detail *detail
rm_ode_solve_fixed_richardson:int32_t:int32_t method, rm_ode_rhs f, void *ctx, double t0,\
 double t1, uint32_t steps, double *y, size_t n, double *err, size_t err_len, double *work,\
 size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_solve_integral_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0,\
 float t1, float *y, size_t n, float *integral, size_t integral_len,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_solve_event_dir_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, rm_ode_event_fn_f32 g,\
 void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options,\
 int32_t direction, float *work, size_t work_len, rm_ode_event_f32 *out,\
 rm_ode_error_detail *detail
rm_ode_solve_fixed_richardson_f32:int32_t:int32_t method, rm_ode_rhs_f32 f, void *ctx, float t0,\
 float t1, uint32_t steps, float *y, size_t n, float *err, size_t err_len, float *work,\
 size_t work_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dop853_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_dop853_step:int32_t:rm_ode_rhs f, void *ctx, double t, double h, const double *y,\
 size_t n, double *k, size_t k_len, double *y_new, double *err5, double *err3,\
 rm_ode_error_detail *detail
rm_ode_dop853_error_norm:int32_t:const double *err5, const double *err3, const double *y0,\
 const double *y1, size_t n, double atol, double rtol, double *out,\
 rm_ode_error_detail *detail
rm_ode_dop853_dense_prepare:int32_t:rm_ode_rhs f, void *ctx, double t, double h,\
 const double *y, size_t n, const double *y_new, double *k, size_t k_len, double *rc,\
 size_t rc_len, rm_ode_error_detail *detail
rm_ode_dop853_dense_eval:int32_t:double t0, double h, const double *y0, size_t n,\
 const double *rc, size_t rc_len, double t, double *out, size_t out_len,\
 rm_ode_error_detail *detail
rm_ode_dop853_solve:int32_t:rm_ode_rhs f, void *ctx, double t0, double t1, double *y,\
 size_t n, const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_dop853_solve_dense:int32_t:rm_ode_rhs f, void *ctx, double t0, double *y, size_t n,\
 const double *t_out, size_t t_out_len, double *y_out, size_t y_out_len,\
 const rm_ode_options *options, double *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_dop853_solve_event:int32_t:rm_ode_rhs f, rm_ode_event_fn g, void *ctx, double t0,\
 double t1, double *y, size_t n, const rm_ode_options *options, double *work,\
 size_t work_len, rm_ode_event *out, rm_ode_error_detail *detail
rm_ode_dop853_step_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t, float h,\
 const float *y, size_t n, float *k, size_t k_len, float *y_new, float *err5, float *err3,\
 rm_ode_error_detail *detail
rm_ode_dop853_error_norm_f32:int32_t:const float *err5, const float *err3, const float *y0,\
 const float *y1, size_t n, float atol, float rtol, float *out, rm_ode_error_detail *detail
rm_ode_dop853_dense_prepare_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t, float h,\
 const float *y, size_t n, const float *y_new, float *k, size_t k_len, float *rc,\
 size_t rc_len, rm_ode_error_detail *detail
rm_ode_dop853_dense_eval_f32:int32_t:float t0, float h, const float *y0, size_t n,\
 const float *rc, size_t rc_len, float t, float *out, size_t out_len,\
 rm_ode_error_detail *detail
rm_ode_dop853_solve_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y,\
 size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len,\
 rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dop853_solve_dense_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t0, float *y,\
 size_t n, const float *t_out, size_t t_out_len, float *y_out, size_t y_out_len,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_dop853_solve_event_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_event_fn_f32 g, void *ctx,\
 float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work,\
 size_t work_len, rm_ode_event_f32 *out, rm_ode_error_detail *detail
rm_ode_radau5_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_radau5_fd_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_radau5_tableau:int32_t:double *c, double *a, rm_ode_error_detail *detail
rm_ode_radau5_interp:int32_t:double theta, const double *y0, size_t y0_len, const double *z,\
 size_t z_len, double *out, size_t out_len, rm_ode_error_detail *detail
rm_ode_radau5:int32_t:rm_ode_rhs f, rm_ode_jacobian jac, void *ctx, double t0, double t1,\
 double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_radau5_observe:int32_t:rm_ode_rhs f, rm_ode_jacobian jac, rm_ode_radau_observer observe,\
 void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options,\
 double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_radau5_mass:int32_t:rm_ode_rhs f, rm_ode_jacobian jac, const double *mass,\
 size_t mass_len, void *ctx, double t0, double t1, double *y, size_t n,\
 const rm_ode_options *options, double *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_radau5_fd:int32_t:rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n,\
 const rm_ode_options *options, double *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_radau5_mass_fd:int32_t:rm_ode_rhs f, const double *mass, size_t mass_len, void *ctx,\
 double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work,\
 size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_bdf_fd_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_bdf_band_work_len:int32_t:size_t n, size_t kl, size_t ku, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_interp:int32_t:double s, size_t order, const double *d, size_t d_len, double *out,\
 size_t out_len, rm_ode_error_detail *detail
rm_ode_bdf:int32_t:rm_ode_rhs f, rm_ode_jacobian jac, void *ctx, double t0, double t1,\
 double *y, size_t n, const rm_ode_options *options, double *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_bdf_observe:int32_t:rm_ode_rhs f, rm_ode_jacobian jac, rm_ode_bdf_observer observe,\
 void *ctx, double t0, double t1, double *y, size_t n, const rm_ode_options *options,\
 double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_fd:int32_t:rm_ode_rhs f, void *ctx, double t0, double t1, double *y, size_t n,\
 const rm_ode_options *options, double *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_bdf_band:int32_t:rm_ode_rhs f, rm_ode_jacobian jac, void *ctx, size_t kl, size_t ku,\
 double t0, double t1, double *y, size_t n, const rm_ode_options *options, double *work,\
 size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_fixed:int32_t:size_t order, uint32_t steps, rm_ode_rhs f, rm_ode_jacobian jac,\
 void *ctx, double t0, double h, const double *hist, size_t hist_len, double *y, size_t n,\
 double *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_error_detail *detail
rm_ode_radau5_work_len_f32:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_radau5_fd_work_len_f32:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_radau5_tableau_f32:int32_t:float *c, float *a, rm_ode_error_detail *detail
rm_ode_radau5_interp_f32:int32_t:float theta, const float *y0, size_t y0_len, const float *z,\
 size_t z_len, float *out, size_t out_len, rm_ode_error_detail *detail
rm_ode_radau5_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, void *ctx, float t0,\
 float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work,\
 size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_radau5_observe_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac,\
 rm_ode_radau_observer_f32 observe, void *ctx, float t0, float t1, float *y, size_t n,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_radau5_mass_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, const float *mass,\
 size_t mass_len, void *ctx, float t0, float t1, float *y, size_t n,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_radau5_fd_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y,\
 size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_radau5_mass_fd_f32:int32_t:rm_ode_rhs_f32 f, const float *mass, size_t mass_len,\
 void *ctx, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options,\
 float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_work_len_f32:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_bdf_fd_work_len_f32:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_bdf_band_work_len_f32:int32_t:size_t n, size_t kl, size_t ku, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_interp_f32:int32_t:float s, size_t order, const float *d, size_t d_len, float *out,\
 size_t out_len, rm_ode_error_detail *detail
rm_ode_bdf_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, void *ctx, float t0,\
 float t1, float *y, size_t n, const rm_ode_options_f32 *options, float *work,\
 size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_observe_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac,\
 rm_ode_bdf_observer_f32 observe, void *ctx, float t0, float t1, float *y, size_t n,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_bdf_fd_f32:int32_t:rm_ode_rhs_f32 f, void *ctx, float t0, float t1, float *y, size_t n,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_bdf_band_f32:int32_t:rm_ode_rhs_f32 f, rm_ode_jacobian_f32 jac, void *ctx, size_t kl,\
 size_t ku, float t0, float t1, float *y, size_t n, const rm_ode_options_f32 *options,\
 float *work, size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_bdf_fixed_f32:int32_t:size_t order, uint32_t steps, rm_ode_rhs_f32 f,\
 rm_ode_jacobian_f32 jac, void *ctx, float t0, float h, const float *hist, size_t hist_len,\
 float *y, size_t n, float *work, size_t work_len, size_t *pivots, size_t pivots_len,\
 rm_ode_error_detail *detail
rm_ode_dae_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_dae_fd_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_dae_band_work_len:int32_t:size_t n, size_t kl, size_t ku, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_dae_consistent_start_work_len:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_dae_consistent_start_fd_work_len:int32_t:size_t n, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_dae:int32_t:rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx, double t0, double t1,\
 double *y, double *yp, size_t n, const rm_ode_options *options, double *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_observe:int32_t:rm_ode_residual f, rm_ode_dae_jacobian jac,\
 rm_ode_bdf_observer observe, void *ctx, double t0, double t1, double *y, double *yp, size_t n,\
 const rm_ode_options *options, double *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_differential:int32_t:rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx,\
 const uint8_t *differential, size_t differential_len, double t0, double t1, double *y,\
 double *yp, size_t n, const rm_ode_options *options, double *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_fd:int32_t:rm_ode_residual f, void *ctx, double t0, double t1, double *y, double *yp,\
 size_t n, const rm_ode_options *options, double *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_band:int32_t:rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx, size_t kl,\
 size_t ku, double t0, double t1, double *y, double *yp, size_t n,\
 const rm_ode_options *options, double *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_consistent_start:int32_t:rm_ode_residual f, rm_ode_dae_jacobian jac, void *ctx,\
 double t0, double *y, double *yp, size_t n, const uint8_t *differential,\
 size_t differential_len, const rm_ode_options *options, double *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_consistent_start_fd:int32_t:rm_ode_residual f, void *ctx, double t0, double *y,\
 double *yp, size_t n, const uint8_t *differential, size_t differential_len,\
 const rm_ode_options *options, double *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_work_len_f32:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_dae_fd_work_len_f32:int32_t:size_t n, size_t *out, rm_ode_error_detail *detail
rm_ode_dae_band_work_len_f32:int32_t:size_t n, size_t kl, size_t ku, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_dae_consistent_start_work_len_f32:int32_t:size_t n, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_dae_consistent_start_fd_work_len_f32:int32_t:size_t n, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_dae_f32:int32_t:rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac, void *ctx, float t0,\
 float t1, float *y, float *yp, size_t n, const rm_ode_options_f32 *options, float *work,\
 size_t work_len, size_t *pivots, size_t pivots_len, rm_ode_stats *out,\
 rm_ode_error_detail *detail
rm_ode_dae_observe_f32:int32_t:rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac,\
 rm_ode_bdf_observer_f32 observe, void *ctx, float t0, float t1, float *y, float *yp, size_t n,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_differential_f32:int32_t:rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac,\
 void *ctx, const uint8_t *differential, size_t differential_len, float t0, float t1, float *y,\
 float *yp, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_fd_f32:int32_t:rm_ode_residual_f32 f, void *ctx, float t0, float t1, float *y,\
 float *yp, size_t n, const rm_ode_options_f32 *options, float *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_band_f32:int32_t:rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac, void *ctx,\
 size_t kl, size_t ku, float t0, float t1, float *y, float *yp, size_t n,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_consistent_start_f32:int32_t:rm_ode_residual_f32 f, rm_ode_dae_jacobian_f32 jac,\
 void *ctx, float t0, float *y, float *yp, size_t n, const uint8_t *differential,\
 size_t differential_len, const rm_ode_options_f32 *options, float *work, size_t work_len,\
 size_t *pivots, size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_dae_consistent_start_fd_f32:int32_t:rm_ode_residual_f32 f, void *ctx, float t0, float *y,\
 float *yp, size_t n, const uint8_t *differential, size_t differential_len,\
 const rm_ode_options_f32 *options, float *work, size_t work_len, size_t *pivots,\
 size_t pivots_len, rm_ode_stats *out, rm_ode_error_detail *detail
rm_ode_richardson_work_len:int32_t:size_t stages, size_t n, size_t *out,\
 rm_ode_error_detail *detail
rm_ode_error_kind:int32_t:int32_t code
rm_ode_error_kind_name:const char *:int32_t code
rm_ode_version:const char *:void""".splitlines():
    _name, _ret, _args = _line.split(":")
    _fields = [] if _args == "void" else [field(v.strip()) for v in _args.split(",")]
    PROTOTYPES.append((_name, _fields, kind(_ret)))
    _fn = getattr(LIB, _name)
    _fn.argtypes = [v[1] for v in _fields]
    _fn.restype = kind(_ret)
