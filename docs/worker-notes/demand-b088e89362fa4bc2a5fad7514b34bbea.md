# Worker notes demand-b088e89362fa4bc2a5fad7514b34bbea

Task: F4 SPA source evidence (D1.14, D1.15, D2.17) via pinned fluids (owner option 2).
Plan: check if fluids is installed in the oracle env; if yes, compare fresh SPA points and record version+hash; if not, stop with owner question and write no unread locator.
- try: venv .venv (gitignored) + pip download fluids==1.3.1 --no-deps to get its sha256
- fluids 1.3.1 wheel sha256 d9097efe...e361 installed by hash into gitignored .venv (system site pkgs); next: wire SPA route X in fresh_points.py
- plan: route X of 3 SPA fns = F.fluids_geocentric / fluids_topocentric / GF.solar_position_x, per field; regenerate with .venv python
- regenerating fresh_points.tsv with .venv python (fluids 1.3.1)
- 2026-12-08T00:05:12Z launcher: no commit for 61 s; 158 s elapsed. Files changed so far: docs/worker-notes/demand-b088e89362fa4bc2a5fad7514b34bbea.md, tools/sverif/fresh_points.py.
- regenerated: 500 SPA rows got fluids x, max |x-o| 2.339e-07 <= 1e-6; next: Rust test + D1.14/D1.15/D2.17 evidence
- added Rust test spa_fresh_points_agree_with_fluids; running focused tests
- sverif tests pass incl new test; next: report/followups/PROVENANCE text
