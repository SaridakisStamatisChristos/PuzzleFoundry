"""Prepare private browser test inputs from the proof-gated public sample packs."""
import json,subprocess,sys,zipfile
from pathlib import Path
exe=Path(sys.argv[1]).resolve();public=Path(sys.argv[2]);out=Path(sys.argv[3]);out.mkdir()
for name in ("number","picture","kakuro-4","star-battle-5","knight-path"):
    with zipfile.ZipFile(public/"site/samples"/(name+".zip")) as z:
        (out/(name+".json")).write_bytes(z.read("00001.json"))
for name in ("kakuro-7","star-battle-8","ships-4","bridges-8"):
    subprocess.run([str(exe),"generate-variant",name,"7",str(out/(name+".json"))],check=True)
