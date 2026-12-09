# Releasing the Python package pyrmathsolar

The workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them to PyPI
when a tag `py-v*` is pushed. Publishing uses PyPI trusted publishing (OIDC): no token and no
secret is stored in the repository.

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version` in the root
`Cargo.toml`. The first PyPI release is 0.1.1 and its tag is `py-v0.1.1`.

## Release steps

1. Bump `version` in `python/pyproject.toml` (the publish job stops when it differs from the tag).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1`. The workflow builds the wheels
   and then publishes them. A tag `v*` (the Rust crate) does not start this workflow.

## Trusted publisher (set up once, before the first release)

The PyPI project `pyrmathsolar` must have a trusted publisher with these fields:

| Field        | Value          |
|--------------|----------------|
| PyPI project | `pyrmathsolar` |
| Owner        | `ricemath`     |
| Repository   | `ricemath-solar` |
| Workflow     | `wheels.yml`   |
| Environment  | `pypi`         |
