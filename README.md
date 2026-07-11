# textwrap2

Python bindings (via [PyO3](https://pyo3.rs)/[maturin](https://www.maturin.rs)) for `textwrap_rs`,
a Rust port of Python's standard-library `textwrap` module.

## Install

```bash
pip install textwrap2
```

## Usage

```python
import textwrap2

textwrap2.wrap("hello world", width=5)
# ['hello', 'world']
```

## Releasing (maintainers)

Wheels are built and published to PyPI by `.github/workflows/publish.yml`, triggered manually
from the Actions tab (`workflow_dispatch`) — nothing is published automatically on push or tag.

Publishing uses [PyPI Trusted Publishing](https://docs.pypi.org/trusted-publishers/) (OIDC),
so no API token is stored in the repo. The trusted publisher is registered on PyPI
(`textwrap2` project → Publishing) with:

- Owner: `akawd`
- Repository name: `textwrap`
- Workflow name: `publish.yml`
- Environment name: `pypi`

The `pypi` environment name must also exist under repo Settings → Environments — it's what
GitHub uses to scope the `id-token: write` permission for the OIDC claim.

To release: bump the version in `pyproject.toml`, commit, then run the workflow manually.
