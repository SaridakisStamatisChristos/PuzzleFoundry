# Daily delivery
Build the executable with `cargo build --release -p puzzlefoundry`. Run:

```sh
python3 scripts/daily_feed.py target/release/puzzlefoundry private-deliveries examples/feed-customers.json --date 2026-12-16
```

The date defaults to UTC. The schedule can be invoked by cron or a local task scheduler. Re-running the same date validates existing deliveries, not overwriting them. A shared private root is the deduplication ledger for both base and custom records. Each new delivery is staged and atomically renamed after proof validation and rendering. Duplicate candidates retry deterministically; other failures stop the run. Each customer/date is atomic, not the entire schedule. The filesystem lock is single-host; do not share it through unreliable network mounts. Recovery after a crash requires an operator to inspect and remove stale .lock/.staging only after confirming no live writer. Keep the delivery directory private; it includes solutions. No network upload, payment, account management or live customer enrollment is enabled.

## Shared commerce reservations
Set commerce's `--delivery-root` to this same root. The Rust publisher checks both daily manifests and immutable purchase reservations under the same lock. Do not remove reservations when revoking a purchase. Old commerce databases with fulfilled keys require explicit audited migration before binding. The shared ledger is for one trusted local host, not a distributed database.
