"""End-to-end qualification of every preset. No failed format is skipped."""
import argparse
import json
import subprocess
import time
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

BASE = ("number", "picture")
CUSTOM = (
    "diagonal", "thermometer", "killer", "jigsaw", "arrow", "cage-arithmetic",
    "cross-sum", "star-placement", "diagonal-9", "thermometer-9", "killer-9",
    "arrow-9", "jigsaw-9", "cage-arithmetic-6", "cross-sum-6", "star-placement-8",
    "loop-3", "knight-path", "king-path", "ships-4", "bridges-8",
    "kakuro-4", "star-battle-5", "kakuro-7", "star-battle-8",
)
def run(exe, *args):
    subprocess.run([str(exe), *map(str, args)], check=True)

def qualify(exe, root, count, seed):
    root.mkdir(exist_ok=False)
    report = []
    for name in BASE + CUSTOM:
        start = time.monotonic()
        folder = root / name
        custom = name in CUSTOM
        if custom:
            run(exe, "generate-variant-batch", name, seed, count, folder)
        else:
            run(exe, "generate", name, seed, count, 2, folder)
        records = sorted(folder.glob("*.json"))
        if len(records) != count:
            raise ValueError(f"{name}: expected {count} records, got {len(records)}")
        keys = set()
        for path in records:
            raw = json.loads(path.read_text(encoding="utf-8"))
            key = raw["canonical"]
            if key in keys:
                raise ValueError(f"{name}: duplicate canonical key")
            keys.add(key)
            run(exe, "verify-custom" if custom else "verify", path)
            if not custom:
                proof = root / f"{name}-{path.stem}.proof.json"
                run(exe, "prove", path, proof)
                run(exe, "check-proof", path, proof)
        archive = root / f"{name}.zip"
        run(exe, "pack-custom" if custom else "pack", folder, archive)
        book = root / f"{name}.pdf"
        run(exe, "book-custom" if custom else "book", folder, name, "6x9", book)
        if not book.read_bytes().startswith(b"%PDF-1.4"):
            raise ValueError(f"{name}: invalid book")
        with zipfile.ZipFile(archive) as z:
            if z.testzip() is not None or len(z.namelist()) != 5 * count or len(set(z.namelist())) != 5 * count:
                raise ValueError(f"{name}: invalid package")
            for item in z.namelist():
                data = z.read(item)
                if item.endswith(".svg"):
                    if ET.fromstring(data).tag != "{http://www.w3.org/2000/svg}svg":
                        raise ValueError(f"{name}: invalid SVG")
                elif item.endswith(".pdf"):
                    if not data.startswith(b"%PDF-1.4") or not data.rstrip().endswith(b"%%EOF"):
                        raise ValueError(f"{name}: invalid PDF")
                elif item.endswith(".json"):
                    obj = json.loads(data)
                    if "proof" not in obj:
                        raise ValueError(f"{name}: missing published proof")
                    destination = root / f"{name}-published-{item}"
                    destination.write_bytes(data)
                    run(exe, "verify-custom" if custom else "check-published", destination)
                    run("node", Path(__file__).with_name("verify_player_record.mjs"), destination)
                else:
                    raise ValueError(f"{name}: unknown package member")
        report.append({"preset": name, "verified": count, "elapsed_ms": round((time.monotonic()-start)*1000)})
        print(f"PASS {name}: {count}", flush=True)
    result = {"presets": len(report), "verified": sum(r["verified"] for r in report), "count_per_preset": count, "seed": seed, "scope": "distinct canonical keys within each preset; no cross-genre isomorphism claim", "records": report}
    (root / "catalogue-summary.json").write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8")
    print(json.dumps(result, indent=2), flush=True)

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("executable", type=Path)
    ap.add_argument("output", type=Path)
    ap.add_argument("--count", type=int, default=3)
    ap.add_argument("--seed", type=int, default=7)
    a = ap.parse_args()
    if not 1 <= a.count <= 100:
        ap.error("count must be 1..100")
    qualify(a.executable.resolve(), a.output, a.count, a.seed)
