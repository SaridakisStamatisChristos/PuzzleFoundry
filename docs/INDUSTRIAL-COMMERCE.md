# Industrial commercial production

All twelve premium product IDs are exposed by the static storefront. The public builder emits proof-checked samples. Checkout remains disabled by default and only test-mode payment links are accepted. Live payment activation is not part of this release.

Persistent inventory is optional; the Rust reservation ledger is the sole deduplication authority. Example:

```
python -m commerce.inventory private/inventory target/release/puzzlefoundry --delivery-root private/shared fill premium-sudoku 10000000 20
python -m commerce.inventory private/inventory target/release/puzzlefoundry --delivery-root private/shared stats
python commerce/server.py --root private/orders --delivery-root private/shared work target/release/puzzlefoundry --inventory private/inventory
python scripts/daily_feed.py target/release/puzzlefoundry private/shared customers.json --inventory private/inventory --date 2026-12-18
```

Inventory import checks the proof of every exact stored record, deduplicates canonical keys, and stores its SHA-256. Inventory selection is advisory, never a commitment: shared reservations serialize final acceptance. The worker falls back to fresh generation when inventory runs out. An interrupted SQL publication can be replayed from the immutable Rust reservation.

The delivery root must be private and shared by all workers on one local filesystem. Do not remove stale .lock or .staging while a publisher is active. After confirming all publishers have stopped, an operator may remove the stale lock and unpublished staging directory; never delete committed deliveries or reservations. Distributed locking, automatic stale-lock breaking, power-loss durability, live Stripe, recurring billing and public sample exclusion are not claimed. Deduplication is exact under each supported canonical equivalence, including legacy/premium nonograms and Sudoku, not a proof of arbitrary cross-family graph isomorphism.

The industrial commercial workflow exercises all 12 families, inventory import/replay, purchase and daily delivery, both duplicate directions, a concurrent reservation race, tampering and byte-identical recovery. Public samples are free promotional material outside the customer ledger.
