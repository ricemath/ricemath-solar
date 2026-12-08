Plan: fix gate lint failures (ruff EM102, TRY003) in tools/sverif/fresh_points.py by moving exception messages into variables / a custom exception; then run tools/gate.sh.
- moved SystemExit message into msg variable (EM102/TRY003); running gate
