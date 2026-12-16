import hashlib,hmac,json,tempfile,time,unittest,threading,concurrent.futures,urllib.request,urllib.error
from pathlib import Path
from fulfillment import Ledger,Rejected,verify_event,validate_products,Stripe,work
from server import BoundedHTTPServer,handler
from claim_client import endpoint,save
SID="cs_test_fixture"
PRICE="price_fixture"
P=validate_products({PRICE:{"preset":"number","count":1,"amount":500,"currency":"eur"}})
class FakeStripe:
    def __init__(self):
        self.s={"id":SID,"livemode":False,"mode":"payment","status":"complete","payment_status":"paid","amount_total":500,"currency":"eur"}
        self.l={"has_more":False,"data":[{"price":{"id":PRICE},"quantity":1,"amount_total":500,"currency":"eur"}]}
    def checkout(self,sid): return self.s,self.l
def event(): return {"type":"checkout.session.completed","livemode":False,"data":{"object":{"id":SID}}}
class Tests(unittest.TestCase):
    def test_signature(self):
        body=json.dumps(event()).encode();ts="1000";secret="whsec_fixture"
        sig=hmac.new(secret.encode(),ts.encode()+b"."+body,hashlib.sha256).hexdigest()
        header=f"t={ts},v1={sig}"
        self.assertEqual(verify_event(body,header,secret,1000),event())
        for data,h,now in [(body+b" ",header,1000),(body,header,1301),(body,header+",t=1000",1000),(body,"t=1000,v1=bad",1000)]:
            with self.assertRaises(Rejected): verify_event(data,h,secret,now)
    def test_payment_and_idempotency(self):
        with tempfile.TemporaryDirectory() as d:
            ledger=Ledger(d);stripe=FakeStripe()
            stripe.s["payment_status"]="unpaid"
            self.assertEqual(ledger.ingest(event(),stripe,P),"awaiting payment")
            self.assertIsNone(ledger.next_order())
            stripe.s["payment_status"]="paid";stripe.s["amount_total"]=499
            with self.assertRaises(Rejected): ledger.ingest(event(),stripe,P)
            stripe.s["amount_total"]=500
            for _ in range(2): self.assertEqual(ledger.ingest(event(),stripe,P),"accepted")
            with ledger.connect() as c: self.assertEqual(c.execute("SELECT COUNT(*) FROM orders").fetchone()[0],1)
            path=Path(d)/"fixture.zip";path.write_bytes(b"fixture")
            self.assertTrue(ledger._publish(SID,path,["key1"]))
            self.assertFalse(ledger._publish(SID,path,["key1"]))
            tok=ledger.issue_token(SID);self.assertEqual(ledger.download(tok),b"fixture")
            with self.assertRaises(Rejected): ledger.download("x"*43)
            ledger.artifact(SID).write_bytes(b"tamper")
            with self.assertRaises(Rejected): ledger.download(tok)
            ledger.revoke(SID)
            with self.assertRaises(Rejected): ledger.download(tok)
    def test_claim_concurrency_and_revocation(self):
        with tempfile.TemporaryDirectory() as d:
            ledger=Ledger(d);ledger.ingest(event(),FakeStripe(),P)
            with self.assertRaises(Rejected): ledger.issue_claim(SID)
            path=Path(d)/"fixture.zip";path.write_bytes(b"fixture")
            self.assertTrue(ledger._publish(SID,path,["key1"]))
            claim=ledger.issue_claim(SID)
            def redeem(_):
                try:return ledger.redeem_claim(claim)
                except Rejected:return None
            with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
                results=[t for t in pool.map(redeem,range(16)) if t]
            self.assertEqual(len(results),1)
            self.assertEqual(ledger.download(results[0]),b"fixture")
            with ledger.connect() as c:
                self.assertEqual(c.execute("SELECT consumed FROM claims").fetchone()[0],1)
                self.assertIsNone(c.execute("SELECT 1 FROM claims WHERE digest=?",(claim,)).fetchone())
            second=ledger.issue_claim(SID)
            expired=ledger.issue_claim(SID)
            with ledger.connect() as c:
                c.execute("UPDATE claims SET expires=0 WHERE digest=?",(ledger._secret_digest(expired),))
            with self.assertRaises(Rejected): ledger.redeem_claim(expired)
            self.assertGreaterEqual(ledger.prune_credentials(),2)
            ledger.revoke(SID)
            with self.assertRaises(Rejected): ledger.redeem_claim(second)
            with self.assertRaises(Rejected): ledger.download(results[0])
    def test_http_claim_and_download(self):
        with tempfile.TemporaryDirectory() as d:
            ledger=Ledger(d);ledger.ingest(event(),FakeStripe(),P)
            path=Path(d)/"fixture.zip";path.write_bytes(b"fixture")
            ledger._publish(SID,path,["key1"])
            claim=ledger.issue_claim(SID)
            server=BoundedHTTPServer(("127.0.0.1",0),handler(ledger,FakeStripe(),"whsec_fixture",P))
            thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
            origin="http://127.0.0.1:"+str(server.server_port)
            try:
                self.assertEqual(endpoint(origin),origin)
                with self.assertRaises(ValueError):endpoint("http://example.org")
                out=Path(d)/"download.zip";save(origin,claim,out)
                self.assertEqual(out.read_bytes(),b"fixture")
                req=urllib.request.Request(origin+"/claim",method="POST",headers={"Authorization":"Bearer "+claim})
                with self.assertRaises(urllib.error.HTTPError) as err:urllib.request.urlopen(req,timeout=5)
                self.assertEqual(err.exception.code,403)
                with self.assertRaises(urllib.error.HTTPError) as err:urllib.request.urlopen(origin+"/download?token="+claim,timeout=5)
                self.assertEqual(err.exception.code,404)
            finally:server.shutdown();server.server_close();thread.join()
    def test_bound_delivery_root(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)/"commerce";delivery=Path(d)/"shared"
            Ledger(root,delivery);Ledger(root,delivery)
            with self.assertRaises(Rejected): Ledger(root,Path(d)/"different")
    def test_reject_live_and_unknown_cart(self):
        with self.assertRaises(Rejected): Stripe("sk_live_fixture")
        with tempfile.TemporaryDirectory() as d:
            ledger=Ledger(d);stripe=FakeStripe();e=event();e["livemode"]=True
            with self.assertRaises(Rejected): ledger.ingest(e,stripe,P)
            stripe.l["has_more"]=True
            with self.assertRaises(Rejected): ledger.ingest(event(),stripe,P)
if __name__=="__main__": unittest.main()
