import base64
import concurrent.futures
import json
import pathlib
import tempfile
import unittest
from store import WorldStore, Conflict, validate

def example(n, tick):
    return json.dumps({"format":5,"size":n,"cells":base64.b64encode(bytes(n*n*4)).decode(),
        "heat":base64.b64encode((200).to_bytes(2,"little")*(n*n)).decode(),"ticks":tick,
        "history":[]}, separators=(",",":")).encode()

class StoreTest(unittest.TestCase):
    def test_full_history_and_format(self):
        obj=json.loads(example(450,30000))
        obj["history"]=[[120*i,0,0,0,0,0,0,0] for i in range(1,241)]
        raw=json.dumps(obj,separators=(",",":")).encode()
        self.assertEqual(validate(raw),(5,450))
        obj["history"][1][0]=obj["history"][0][0]
        with self.assertRaises(ValueError):
            validate(json.dumps(obj).encode())
        obj=json.loads(example(300,0))
        obj["format"]=6
        with self.assertRaises(ValueError):
            validate(json.dumps(obj).encode())

    def test_extended_checkpoint_preserves_legacy_and_rejects_malformed_optional_fields(self):
        obj=json.loads(example(450,30000))
        obj["birth"]=obj["heat"]
        obj["random"]=[0xFFFFFFFF,0x80000000,250]
        self.assertEqual(validate(json.dumps(obj).encode()),(5,450))
        for bad in [[1,2,3], [True,1,0], [0,0,256], [1,2]]:
            obj["random"]=bad
            with self.assertRaises(ValueError):
                validate(json.dumps(obj).encode())
        del obj["random"]
        obj["birth"]="AAAA"
        with self.assertRaises(ValueError):
            validate(json.dumps(obj).encode())

    def test_store(self):
        with tempfile.TemporaryDirectory() as d:
            path=pathlib.Path(d)/"saves.db"
            a=WorldStore(path)
            s=example(450,120)
            self.assertEqual(a.put("sea","湿地",s,0),1)
            b=WorldStore(path)
            self.assertEqual(b.get("sea"),(1,s))
            second=example(450,240)
            third=example(450,360)
            def upload(store, payload):
                try: return store.put("sea","湿地",payload,1)
                except Conflict as e: return f"conflict:{e.current}"
            with concurrent.futures.ThreadPoolExecutor(2) as pool:
                result=[f.result() for f in [pool.submit(upload,a,second),pool.submit(upload,b,third)]]
            self.assertCountEqual(result,[2,"conflict:2"])
            self.assertIn(a.get("sea")[1],[second,third])
            self.assertEqual(a.backup("sea"),s)
            with self.assertRaises(ValueError):
                a.put("sea","湿地",b'{"format":5}',2)
            self.assertEqual(a.get("sea")[0],2)
            self.assertEqual(a.put("small","小世界",example(300,0),0),1)
            self.assertEqual(len(a.list()),2)
            self.assertEqual(WorldStore(path).get("sea")[0],2)
if __name__ == "__main__":
    unittest.main()
