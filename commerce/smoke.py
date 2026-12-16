import sys,tempfile,zipfile,io
from pathlib import Path
from fulfillment import Ledger,work
from test_fulfillment import FakeStripe,P,SID,event
with tempfile.TemporaryDirectory() as d:
    ledger=Ledger(d)
    ledger.ingest(event(),FakeStripe(),P)
    assert work(ledger,Path(sys.argv[1]).resolve())=="ready"
    assert work(ledger,Path(sys.argv[1]).resolve())=="idle"
    data=ledger.download(ledger.issue_token(SID))
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        assert len(z.namelist())==5 and z.testzip() is None
    print("Mock paid checkout to verified private download passed")
