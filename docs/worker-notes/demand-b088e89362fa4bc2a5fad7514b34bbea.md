# Worker notes demand-b088e89362fa4bc2a5fad7514b34bbea

Task: F4 SPA source evidence (D1.14, D1.15, D2.17) via pinned fluids (owner option 2).
Plan: check if fluids is installed in the oracle env; if yes, compare fresh SPA points and record version+hash; if not, stop with owner question and write no unread locator.
- try: venv .venv (gitignored) + pip download fluids==1.3.1 --no-deps to get its sha256
