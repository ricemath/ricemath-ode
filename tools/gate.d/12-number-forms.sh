step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check --self-test
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
RICEMATH_ODE_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_ode_wasm.wasm" node --test wasm/tests/number-forms.mjs
