# Assistant examples and search use the same C library as the Python package tests.
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_ODE_LIB="$PWD/target/release/libricemath_ode_capi.so" \
  python3 tools/check_assistant.py pyrmathode --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_ODE_LIB="$PWD/target/release/libricemath_ode_capi.so" \
  python3 tools/check_assistant.py pyrmathode
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
