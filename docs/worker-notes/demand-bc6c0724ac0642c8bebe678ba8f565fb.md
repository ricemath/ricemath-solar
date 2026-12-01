Review existing sunrise/transit/sunset implementation and its oracle against revision 4.
Keep the one-step SPA method and all reference rows.
Measure geocentric route S residuals and apply only the authorized latitude-specific bound.
Run focused Rust tests and the configured gate; change only task files and this required note.
Existing implementation and 194 data rows found; prior route S records five high-latitude failures under the old uniform bound. Added a failing per-site measurement test before updating the generator.
New per-site test failed as expected before generation. Regenerated all rows at 70 digits: latitude 78.2 meets 0.002 degrees; other sites meet 0.001 degrees. Numeric reference rows and C8 bounds remain unchanged.
Initial full gate passed lint and standard tests. Strengthened route S Rust coverage to recompute actual geocentric elevations for every rise/set row instead of only checking header summaries; reducing redundant scaffolding to retain the line budget.
Full gate reached GATE GREEN. Replaced redundant optional route X handling with required numeric replay, and mapped initial estimates together without changing the SPA correction; final gate follows.
