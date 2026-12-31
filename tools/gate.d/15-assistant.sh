step "Assistant catalogue: coverage, examples, questions and packaged resource"
export PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH=python
export RICEMATH_SOLAR_LIB="$PWD/target/release/libricemath_solar_capi.so"
python3 tools/check_assistant.py pyrmathsolar --self-test
python3 tools/check_assistant.py pyrmathsolar
rustc --edition=2024 --test tests/support/assistant.rs -o target/assistant-tests
target/assistant-tests
step "Assistant catalogue in the installed wheel"
test -x target/wheel-venv/bin/python
env -u PYTHONPATH ASSISTANT_EXPECT_WHEEL=1 ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" \
    target/assistant-tests installed_resource_equals_documented_catalogue
env -u PYTHONPATH target/wheel-venv/bin/python tools/check_assistant.py pyrmathsolar
