"""Assemble an isolated static public edition. No private inputs or payments."""
import argparse
import hashlib
import json
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
# Explicit allowlist: never copy the repository, arbitrary directories,
# delivery ledgers, merchant secrets, or customer artifacts.
SITE_FILES = ("index.html", "style.css", "site.mjs", "catalogue.mjs")
PLAYER_FILES = ("index.html", "style.css", "player.mjs", "engine.mjs", "layouts.mjs", "physical.mjs")
SAMPLES = (
    ("number", "Sudoku", False),
    ("picture", "Picture logic", False),
    ("kakuro-4", "Kakuro", True),
    ("star-battle-5", "Star Battle", True),
    ("knight-path", "Knight path", True),
)
import sys
sys.path.insert(0,str(REPO))
from commerce.fulfillment import premium_commands
SAMPLES += tuple((p,t,True) for p,t in [["premium-sudoku","Classic Sudoku"],["premium-nonogram","Nonogram"],["premium-killer","Killer Sudoku"],["premium-kakuro","Kakuro"],["premium-cross-sums","Cross Sums"],["premium-arithmetic","Arithmetic cages"],["premium-star-battle","Star Battle"],["premium-battleships","Battleships"],["premium-bridges","Bridges"],["premium-slitherlink","Slitherlink"],["premium-knight-path","Knight Path"],["premium-king-path","King Path"]])
def call(exe, *args):
    subprocess.run([str(exe), *map(str,args)], check=True)

def build(exe, destination, seed):
    if destination.exists() or destination.is_symlink():
        raise ValueError("destination must not already exist")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix=".public-site-",dir=destination.parent) as temp:
        stage=Path(temp)/"publish"
        stage.mkdir()
        (stage/"site"/"samples").mkdir(parents=True)
        (stage/"player").mkdir()
        for folder,files in (("site",SITE_FILES),("player",PLAYER_FILES)):
            for name in files:
                shutil.copyfile(REPO/folder/name, stage/folder/name)
        work=Path(temp)/"work"
        work.mkdir()
        manifest=[]
        for i,(preset,title,custom) in enumerate(SAMPLES):
            candidates=work/preset
            premium=preset.startswith("premium-")
            if premium:
                args,kind=premium_commands(preset,seed+i,1,candidates);call(exe,*args)
            else: call(exe,"generate-variant-batch" if custom else "generate",preset,seed+i,1,*([] if custom else [1]),candidates)
            archive=stage/"site"/"samples"/f"{preset}.zip"
            call(exe,"pack-"+kind if premium else ("pack-custom" if custom else "pack"),candidates,archive)
            with zipfile.ZipFile(archive) as z:
                expected={"00001.json","00001.svg","00001-solution.svg","00001.pdf","00001-solution.pdf"}
                if premium:expected.add("00001-guide.md")
                if set(z.namelist())!=expected or len(z.namelist())!=len(expected) or z.testzip() is not None:
                    raise ValueError("unexpected sample archive")
                raw=z.read("00001.json")
                record=json.loads(raw)
                if "proof" not in record:
                    raise ValueError("missing sample proof")
                check=work/f"{preset}.json"
                check.write_bytes(raw)
                call(exe,"verify-"+kind if premium else ("verify-custom" if custom else "check-published"),check)
                call("node",REPO/"scripts"/"verify_player_record.mjs",check)
                svg=z.read("00001.svg")
                if ET.fromstring(svg).tag!="{http://www.w3.org/2000/svg}svg":
                    raise ValueError("invalid SVG")
                pdf=z.read("00001.pdf")
                if not pdf.startswith(b"%PDF-1.4") or not pdf.rstrip().endswith(b"%%EOF"):
                    raise ValueError("invalid PDF")
                (archive.parent/f"{preset}.svg").write_bytes(svg)
                (archive.parent/f"{preset}.pdf").write_bytes(pdf)
            manifest.append({"id":preset,"title":title,"sha256":hashlib.sha256(archive.read_bytes()).hexdigest(),"bytes":archive.stat().st_size})
        (stage/"site"/"samples.mjs").write_text("export const samples="+json.dumps(manifest,ensure_ascii=True,separators=(",",":"))+";\n",encoding="utf-8")
        (stage/"site"/"samples"/"manifest.json").write_text(json.dumps({"schema":"puzzlefoundry-public-samples-v1","samples":manifest},indent=2)+"\n",encoding="utf-8")
        (stage/"index.html").write_text('<!doctype html><html lang="en"><meta charset="utf-8"><title>PuzzleFoundry</title><p><a href="site/">Open PuzzleFoundry storefront</a></p></html>\n',encoding="utf-8")
        # A new directory is published only after all sample checks succeed.
        stage.rename(destination)
    print(f"Built {len(manifest)} verified public samples at {destination}")

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("executable",type=Path)
    p.add_argument("output",type=Path)
    p.add_argument("--seed",type=int,default=7000)
    a=p.parse_args()
    if not 0<=a.seed<2**64-len(SAMPLES):
        p.error("invalid seed")
    build(a.executable.resolve(),a.output.resolve(),a.seed)
