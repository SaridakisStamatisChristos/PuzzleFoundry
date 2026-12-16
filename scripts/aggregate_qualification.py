"""Fail closed unless every expected shard completes and all records are distinct."""
import argparse
import collections
import json
from pathlib import Path

def aggregate(root, count, shards):
    keys = set()
    distribution = collections.Counter()
    genres = collections.Counter()
    elapsed = {}
    seen_shards = set()
    for path in sorted(root.glob("*/summary.json")):
        summary = json.loads(path.read_text(encoding="utf-8"))
        genre = summary["genre"]
        seed = summary["seed"]
        if genre not in ("number", "picture") or seed not in {1000000 * i for i in range(1, shards + 1)}:
            raise ValueError(f"unexpected shard {genre} {seed}")
        shard = (genre, seed)
        if shard in seen_shards or summary["requested"] != count or summary["verified"] != count:
            raise ValueError(f"incomplete or duplicate shard {shard}")
        seen_shards.add(shard)
        rows = [json.loads(s) for s in path.with_name("records.ndjson").read_text(encoding="utf-8").splitlines()]
        if len(rows) != count:
            raise ValueError(f"wrong record count {shard}")
        for row in rows:
            key = row["canonical"]
            if row["genre"] != genre or not isinstance(key, str) or not key or row["proof_clauses"] < 1:
                raise ValueError(f"invalid evidence {shard}")
            if not seed <= row["seed"] < seed + count * 32:
                raise ValueError(f"record outside shard seed interval {shard}")
            if key in keys:
                raise ValueError(f"duplicate canonical puzzle: {key}")
            keys.add(key)
            genres[genre] += 1
            distribution[genre + ":" + row["difficulty"]] += 1
        elapsed[genre + ":" + str(seed)] = summary["elapsed_ms"]
    expected = {(g, 1000000 * i) for g in ("number", "picture") for i in range(1, shards + 1)}
    if seen_shards != expected:
        raise ValueError(f"missing shards: {sorted(expected - seen_shards)}")
    if len(keys) != 2 * count * shards:
        raise ValueError("aggregate cardinality mismatch")
    return {"verified": len(keys), "genres": dict(genres), "difficulty": dict(distribution), "shard_elapsed_ms": elapsed}

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("root", type=Path)
    ap.add_argument("--count", type=int, default=1000)
    ap.add_argument("--shards", type=int, default=5)
    ap.add_argument("--output", type=Path, default=Path("qualification-summary.json"))
    a = ap.parse_args()
    if not 1 <= a.count <= 10000 or not 1 <= a.shards <= 100:
        ap.error("invalid shard configuration")
    result = aggregate(a.root, a.count, a.shards)
    a.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=2, sort_keys=True))
