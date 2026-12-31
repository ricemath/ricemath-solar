step "Language functions: checker regression tests and strict lint"
ruff check --config tools/lint/ruff.toml tools/check_language_functions.py
node tests/language_functions.mjs
step "Language functions: every language and the compiled C exports match the headers"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_solar_capi.so
