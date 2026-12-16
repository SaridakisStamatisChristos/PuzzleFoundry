"""Validate public artifact allowlist, hashes and local link structure."""
import hashlib
import json
import sys
import zipfile
from pathlib import Path
from build_public_site import SITE_FILES, PLAYER_FILES, SAMPLES

root=Path(sys.argv[1])
expected={"index.html","site/samples.mjs","site/samples/manifest.json"}
expected.update("site/"+p for p in SITE_FILES)
expected.update("player/"+p for p in PLAYER_FILES)
for preset,_,_ in SAMPLES:
    expected.update("site/samples/"+preset+"."+ext for ext in ("svg","pdf","zip"))
actual={p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()}
assert actual==expected,(actual-expected,expected-actual)
m=json.loads((root/"site/samples/manifest.json").read_text(encoding="utf-8"))
assert len(m["samples"])==len(SAMPLES)
for record in m["samples"]:
    archive=root/"site/samples"/(record["id"]+".zip")
    assert hashlib.sha256(archive.read_bytes()).hexdigest()==record["sha256"]
    assert archive.stat().st_size==record["bytes"]
    with zipfile.ZipFile(archive) as z:
        assert z.testzip() is None
        assert "proof" in json.loads(z.read("00001.json"))
assert "checkout:{}" in (root/"site/catalogue.mjs").read_text(encoding="utf-8"),"default public build must not enable checkout"
print("Public build allowlist, checksums and sample archives passed")
