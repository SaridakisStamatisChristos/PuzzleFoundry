import hashlib,hmac,json,tempfile,time,unittest
from pathlib import Path
from fulfillment import Ledger,Rejected,verify_event,validate_products,Stripe,work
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
