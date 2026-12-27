I will inspect the retained gate failure and compare the packaging configuration with the root NOTICE.
I will trace where NOTICE is copied during source and wheel builds, then fix only the task-scoped cause.
I will run focused packaging and notice checks; the whole gate is too long for this session budget.
The source package failure came from duplicate NOTICE candidates; build_sdist.sh now links and restores NOTICE with the two LICENSE files.
The targeted pytest collection cannot import the Python package without a built C library; Maturin is also unavailable, so I am finishing with static packaging checks and the NOTICE generator check.
