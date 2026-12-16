"""Deterministic local daily delivery, safe to rerun. No external services."""
import argparse
import datetime as dt
import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import Path
from qualify_catalogue import BASE, CUSTOM
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from commerce.fulfillment import PREMIUM,premium_commands
ID = re.compile(r"[A-Za-z0-9_-]{1,64}\Z")

def run(exe, *args):
    return subprocess.run([str(exe), *map(str, args)], capture_output=True, text=True, check=False)

def require(result):
    if result.returncode:
        raise RuntimeError(result.stderr.strip() or "command failed")
    return result.stdout.strip()

def plan(path):
    raw = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(raw, list) or not 1 <= len(raw) <= 1000:
        raise ValueError("configuration must contain 1..1000 customer records")
    seen=set()
    for c in raw:
        if not isinstance(c, dict) or set(c) != {"customer", "preset"} or not isinstance(c["customer"], str) or not ID.fullmatch(c["customer"]) or c["preset"] not in set(BASE + CUSTOM) | PREMIUM or c["customer"] in seen:
            raise ValueError("invalid or duplicate customer")
        seen.add(c["customer"])
    return sorted(raw, key=lambda x:x["customer"])

def validate_existing(exe, folder, customer, date, preset):
    if folder.is_symlink() or not folder.is_dir():
        raise ValueError("invalid committed delivery path")
    manifest = json.loads((folder/"manifest.json").read_text(encoding="utf-8"))
    raw = json.loads((folder/"puzzle.json").read_text(encoding="utf-8"))
    expected = raw["puzzle"].get("genre") if preset in BASE else raw["puzzle"].get("name")
    if preset in BASE:
        expected = {"number_placement":"number", "picture_grid":"picture"}.get(expected)
    if preset in PREMIUM:
        kind=premium_commands(preset,0,1,"unused")[1]
        expected="premium-"+(raw["puzzle"]["name"].removesuffix("-premium") if kind=="physical" else kind)
    if manifest["customer"] != customer or manifest["date"] != date or expected != preset or manifest["keys"] != [raw["canonical"]]:
        raise ValueError("existing delivery conflicts with schedule")
    require(run(exe,"verify-"+kind if preset in PREMIUM else ("check-published" if preset in BASE else "verify-custom"),folder/"puzzle.json"))
    for name in ("puzzle.svg","puzzle.pdf"):
        if not (folder/name).is_file() or (folder/name).stat().st_size==0:
            raise ValueError("existing delivery has missing output")

def schedule(exe,root,config,date,inventory=None):
    customers=plan(config)
    root.mkdir(parents=True,exist_ok=True)
    for c in customers:
        customer,preset=c["customer"],c["preset"]
        folder=root/f"{customer}--{date}"
        if folder.exists():
            validate_existing(exe,folder,customer,date,preset)
            print(f"EXISTS {customer} {date}",flush=True)
            continue
        delivered=False
        for offset in range(64):
            digest=hashlib.sha256(f"puzzlefoundry-v1:{date}:{customer}:{preset}:{offset}".encode()).digest()
            seed=int.from_bytes(digest[:8],"big")
            with tempfile.TemporaryDirectory() as tmp:
                tmp=Path(tmp)
                if preset in PREMIUM:
                    args,kind=premium_commands(preset,seed,1,tmp/"candidate")
                    if inventory is None or offset>=32 or not inventory.stage(preset,1,tmp/"candidate",offset,root):require(run(exe,*args))
                    source=tmp/"candidate"/"00001.json"
                elif preset in BASE:
                    require(run(exe,"generate",preset,seed,1,1,tmp/"candidate"))
                    source=tmp/"candidate"/"00001.json"
                else:
                    source=tmp/"candidate.json"
                    require(run(exe,"generate-variant",preset,seed,source))
                result=run(exe,"feed-premium" if preset in PREMIUM else ("feed" if preset in BASE else "feed-custom"),root,customer,date,source)
                if result.returncode==0:
                    validate_existing(exe,folder,customer,date,preset)
                    delivered=True
                    print(f"DELIVERED {customer} {date}",flush=True)
                    break
                if "feed locked" in result.stderr:
                    import time
                    time.sleep(.2)
                    continue
                if "puzzle already delivered to a customer" not in result.stderr:
                    require(result)
        if not delivered:
            raise RuntimeError(f"duplicate retry budget exhausted for {customer}")

if __name__=="__main__":
    ap=argparse.ArgumentParser()
    ap.add_argument("executable",type=Path)
    ap.add_argument("root",type=Path)
    ap.add_argument("config",type=Path)
    ap.add_argument("--date",default=dt.datetime.now(dt.timezone.utc).date().isoformat())
    ap.add_argument("--inventory",type=Path)
    a=ap.parse_args()
    if dt.date.fromisoformat(a.date).isoformat()!=a.date:
        ap.error("date must be YYYY-MM-DD")
    from commerce.inventory import Inventory
    schedule(a.executable.resolve(),a.root.resolve(),a.config,a.date,Inventory(a.inventory,a.executable) if a.inventory else None)
