step "Repository basics"
python3 -I tools/parts.py --write
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
