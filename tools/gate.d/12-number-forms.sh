step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
node wasm/tests/number_forms.mjs target/wasm/solar.wasm
node wasm/tests/number_form_examples.mjs target/wasm/solar.wasm
