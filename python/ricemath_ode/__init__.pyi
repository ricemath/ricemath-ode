from enum import IntEnum

from ._errors import OdeError as OdeError
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str

class Method(IntEnum):
    BS23 = 0
    DOPRI5 = 1
    RKF45 = 2
    CASH_KARP = 3
    RK4 = 4

class Options:
    def __init__(
        self,
        rtol: float = ...,
        atol: float = ...,
        first_step: float = ...,
        max_step: float = ...,
        max_steps: int = ...,
    ) -> None: ...

class Stats:
    def __init__(
        self, steps: int, accepted: int, rejected: int, evaluations: int, jacobians: int
    ) -> None: ...

class Event:
    def __init__(self, t: float, found: bool, stats: Stats) -> None: ...

class Accepted:
    def __init__(
        self,
        t0: float,
        t1: float,
        y0: tuple[float, ...],
        y1: tuple[float, ...],
        f0: tuple[float, ...],
        f1: tuple[float, ...],
    ) -> None: ...

class EventOptions:
    def __init__(self, solve: Options = ..., direction: int = ...) -> None: ...

def error_norm(err: object, y0: object, y1: object, atol: object, rtol: object) -> object: ...
def error_norm_f32(err: object, y0: object, y1: object, atol: object, rtol: object) -> object: ...
def initial_step(
    f: object,
    t0: object,
    t1: object,
    y0: object,
    f0: object,
    q: object,
    options: object,
    work: object,
) -> object: ...
def initial_step_f32(
    f: object,
    t0: object,
    t1: object,
    y0: object,
    f0: object,
    q: object,
    options: object,
    work: object,
) -> object: ...
def hermite(step: object, t: object, out: object) -> object: ...
def hermite_f32(step: object, t: object, out: object) -> object: ...
def step(
    tableau: object,
    f: object,
    t: object,
    h: object,
    y: object,
    k: object,
    y_new: object,
    err: object,
) -> object: ...
def step_f32(
    tableau: object,
    f: object,
    t: object,
    h: object,
    y: object,
    k: object,
    y_new: object,
    err: object,
) -> object: ...
def work_len(stages: object, n: object) -> object: ...
def work_len_f32(stages: object, n: object) -> object: ...
def solve(
    tableau: object, f: object, t0: object, t1: object, y: object, options: object, work: object
) -> object: ...
def solve_f32(
    tableau: object, f: object, t0: object, t1: object, y: object, options: object, work: object
) -> object: ...
def solve_with(
    tableau: object,
    f: object,
    t0: object,
    t1: object,
    y: object,
    options: object,
    work: object,
    observe: object,
) -> object: ...
def solve_with_f32(
    tableau: object,
    f: object,
    t0: object,
    t1: object,
    y: object,
    options: object,
    work: object,
    observe: object,
) -> object: ...
def solve_dense(
    tableau: object,
    f: object,
    t0: object,
    y: object,
    t_out: object,
    y_out: object,
    options: object,
    work: object,
) -> object: ...
def solve_dense_f32(
    tableau: object,
    f: object,
    t0: object,
    y: object,
    t_out: object,
    y_out: object,
    options: object,
    work: object,
) -> object: ...
def solve_integral(
    tableau: object,
    f: object,
    t0: object,
    t1: object,
    y: object,
    integral: object,
    options: object,
    work: object,
) -> object: ...
def solve_integral_f32(
    tableau: object,
    f: object,
    t0: object,
    t1: object,
    y: object,
    integral: object,
    options: object,
    work: object,
) -> object: ...
def solve_event(
    tableau: object,
    f: object,
    g: object,
    t0: object,
    t1: object,
    y: object,
    options: object,
    work: object,
) -> object: ...
def solve_event_f32(
    tableau: object,
    f: object,
    g: object,
    t0: object,
    t1: object,
    y: object,
    options: object,
    work: object,
) -> object: ...
def solve_event_dir(
    tableau: object,
    f: object,
    g: object,
    t0: object,
    t1: object,
    y: object,
    event_options: object,
    work: object,
) -> object: ...
def solve_event_dir_f32(
    tableau: object,
    f: object,
    g: object,
    t0: object,
    t1: object,
    y: object,
    event_options: object,
    work: object,
) -> object: ...
def solve_fixed(
    tableau: object, f: object, t0: object, t1: object, steps: object, y: object, work: object
) -> object: ...
def solve_fixed_f32(
    tableau: object, f: object, t0: object, t1: object, steps: object, y: object, work: object
) -> object: ...
def richardson_work_len(stages: object, n: object) -> object: ...
def richardson_work_len_f32(stages: object, n: object) -> object: ...
def solve_fixed_richardson(
    tableau: object,
    f: object,
    t0: object,
    t1: object,
    steps: object,
    y: object,
    err: object,
    work: object,
) -> object: ...
def solve_fixed_richardson_f32(
    tableau: object,
    f: object,
    t0: object,
    t1: object,
    steps: object,
    y: object,
    err: object,
    work: object,
) -> object: ...
