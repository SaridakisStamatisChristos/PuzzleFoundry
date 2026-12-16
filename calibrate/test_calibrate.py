import hashlib,json,tempfile,unittest,uuid
from pathlib import Path
from calibrate import pava,fit,observations
class Tests(unittest.TestCase):
    def test_pava(self):
        self.assertEqual(pava({1:[8],2:[4],3:[9]}),[{"low":1,"high":2,"seconds":6.0,"puzzles":2},{"low":3,"high":3,"seconds":9.0,"puzzles":1}])
    def test_holdout_and_fixture(self):
        ref={};rows=[]
        for i in range(25):
            d=hashlib.sha256(str(i).encode()).hexdigest()
            ref[d]={"genre":"number","preset":"number","width":9,"height":9,"scheme":"heuristic-grade-v1","score":i}
            for _ in range(2): rows.append({"puzzle_hash":d,"seconds":20+i*3})
        result=fit(ref,rows,{},"fixture")
        group=result["groups"][0]
        self.assertEqual(group["status"],"fixture_only")
        self.assertEqual(group["holdout_puzzles"],5)
        self.assertEqual(group["train_puzzles"],20)
        self.assertEqual(fit(ref,rows[:4],{},"observed")["groups"][0]["status"],"insufficient_data")
    def test_duplicate_and_invalid(self):
        d="a"*64;ref={d:{"genre":"number","width":9,"height":9}}
        row={"schema":"puzzlefoundry-local-timing-v2","genre":"number","width":9,"height":9,"seconds":100,"hints":0,"puzzle_hash":d,"attempt_id":str(uuid.uuid4())}
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)
            for i,r in enumerate([row,row,{**row,"hints":1},{**row,"attempt_id":str(uuid.uuid4()),"puzzle_hash":"b"*64}]):
                (p/f"{i}.json").write_text(json.dumps(r))
            accepted,rejected=observations(ref,p.glob("*.json"))
            self.assertEqual(len(accepted),1);self.assertEqual(sum(rejected.values()),3)
            (p/"4.json").write_text(json.dumps({**row,"seconds":101}))
            accepted,rejected=observations(ref,p.glob("*.json"))
            self.assertEqual(accepted,[])
if __name__=="__main__": unittest.main()
