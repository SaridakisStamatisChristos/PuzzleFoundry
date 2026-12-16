import json, tempfile, threading, time, unittest, urllib.request, urllib.error, sys, os
from pathlib import Path
from workstation.server import Workstation,LocalServer,validate,Invalid
EXE=Path(os.environ["PUZZLEFOUNDRY_EXE"]).resolve()
class TestWorkstation(unittest.TestCase):
    def test_validation(self):
        d=dict(action="generate",preset="premium-sudoku",tier="beginner",seed="18446744073709551615",count=1,budget=128)
        self.assertEqual(validate(d)["seed"],d["seed"])
        for patch in (dict(seed="18446744073709551616"),dict(count=True),dict(preset="../bad"),dict(tier="any"),dict(budget=0),dict(path="/tmp")):
            with self.assertRaises(Invalid):validate({**d,**patch})
        with self.assertRaises(Invalid):validate(dict(action="book",jobs=["../x"],title="bad"))
    def test_http_and_recovery(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);ws=Workstation(root,EXE);server=LocalServer(("127.0.0.1",0),ws)
            t=threading.Thread(target=server.serve_forever,daemon=True);t.start()
            headers={"X-Workstation-Token":server.token}
            def req(path,data=None,extra=None):
                h={**headers,**(extra or {})}
                if data is not None:h["Content-Type"]="application/json"
                return urllib.request.urlopen(urllib.request.Request(server.origin+path,data=None if data is None else json.dumps(data).encode(),headers=h),timeout=15)
            try:
                for extra in ({"X-Workstation-Token":"wrong"},{"Host":"evil.example"},{"Origin":"https://evil.example"}):
                    with self.assertRaises(urllib.error.HTTPError) as err:req("/api/jobs",extra=extra)
                    self.assertEqual(err.exception.code,403)
                with self.assertRaises(urllib.error.HTTPError) as err:req("/api/jobs",dict(action="book",jobs=["../x"],title="bad"))
                self.assertEqual(err.exception.code,400)
                with self.assertRaises(Invalid):Workstation(root,EXE)
                s=json.load(req("/api/jobs",dict(action="generate",preset="premium-sudoku",tier="beginner",seed="7",count=1,budget=256)))
                for _ in range(600):
                    job=next(j for j in json.load(req("/api/jobs")) if j["id"]==s["id"])
                    if job["status"] not in ("queued","running"):break
                    time.sleep(.1)
                self.assertEqual(job["status"],"ready",job)
                self.assertEqual(req("/api/file/"+s["id"]+"/puzzles.zip").read(2),b"PK")
                with self.assertRaises(urllib.error.HTTPError):req("/api/file/"+s["id"]+"/state.json")
            finally:server.shutdown();server.server_close();t.join();ws.close()
            # Simulate incomplete state on process restart.
            job["status"]="running";(root/"jobs"/s["id"]/"state.json").write_text(json.dumps(job))
            ws=Workstation(root,EXE)
            try:self.assertEqual(ws.state(s["id"])["status"],"interrupted")
            finally:ws.close()
if __name__=="__main__":unittest.main()
