import json
import tempfile
import unittest
from pathlib import Path
from aggregate_qualification import aggregate

class AggregateTests(unittest.TestCase):
    def test_complete_missing_duplicate(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for genre in ("number", "picture"):
                p = root / genre
                p.mkdir()
                (p / "summary.json").write_text(json.dumps({"genre":genre,"seed":1000000,"requested":1,"verified":1,"elapsed_ms":1}))
                (p / "records.ndjson").write_text(json.dumps({"genre":genre,"seed":1000000,"canonical":genre,"proof_clauses":1,"difficulty":"easy"})+"\n")
            self.assertEqual(aggregate(root, 1, 1)["verified"], 2)
            p = root / "picture" / "records.ndjson"
            p.write_text(json.dumps({"genre":"picture","seed":1000000,"canonical":"number","proof_clauses":1,"difficulty":"easy"})+"\n")
            with self.assertRaisesRegex(ValueError, "duplicate canonical"):
                aggregate(root, 1, 1)
            (root / "picture" / "summary.json").unlink()
            with self.assertRaisesRegex(ValueError, "missing shards"):
                aggregate(root, 1, 1)
if __name__ == "__main__":
    unittest.main()
