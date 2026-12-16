# Desktop workstation

Run after building the release Rust executable:

```
python workstation/server.py target/release/puzzlefoundry private/workstation
```

On Windows use target/release/puzzlefoundry.exe. The launcher opens the local browser at 127.0.0.1:8095. Use --port to change the port, --no-browser for headless use, and --inventory / --delivery-root to point at the existing commercial inventory and shared reservation ledger. Do not share the private workspace through a public web server.

All twelve premium families, difficulty selectors, deterministic seeds, Nonogram dimensions and artwork themes are supported. Each job persists its request, status, outputs and result in the private workspace. Ready generation batches can be previewed, downloaded, added to inventory or combined into a book. Full print editions use the dependencies in scripts/print-requirements.txt plus Ghostscript, Poppler and an embeddable font (see docs/PRINT.md).

The workstation serializes jobs, validates all parameters, invokes the existing executable without a shell, rechecks proofs and exposes only explicitly enumerated artifacts. It binds to loopback, checks Host and Origin and requires a per-launch token for the API. It is an operator tool, not a multi-user server. It makes no payment calls. Inventory imports are per-batch commits; a failed multi-batch import can be retried idempotently.

If the process crashes, confirm it is stopped before manually removing .workstation-lock from the workspace. On restart unfinished jobs are marked interrupted; completed jobs remain available. No automatic deletion or overwriting of prior outputs. The browser remains the UI runtime; there is no native OS installer in this release.
