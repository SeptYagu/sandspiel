import concurrent.futures
from http.client import HTTPConnection
import json
from pathlib import Path
import tempfile
import threading
import unittest

from service import COOKIE, digest, make_server
from test_store import example

PASSWORD = "a synthetic test password only"
HOST = "sandbox.example.test"
ORIGIN = "https://" + HOST
API = "/save-api/"


class ServiceTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = Path(self.tmp.name)
        salt = b"deterministic test salt"
        (self.path / "password.json").write_text(json.dumps({"salt":salt.hex(),"digest":digest(PASSWORD,salt).hex()}))
        self.server = make_server(self.path, ORIGIN, 0)
        th = threading.Thread(target=self.server.serve_forever, daemon=True)
        th.start()
        def stop():
            self.server.shutdown()
            self.server.server_close()
            th.join()
        self.addCleanup(stop)

    def req(self, method, leaf, data=None, cookie=None, origin=ORIGIN, host=HOST):
        conn = HTTPConnection("127.0.0.1", self.server.server_port, timeout=4)
        hdr = {"Host":host}
        if method != "GET": hdr["Origin"] = origin
        if data is not None: hdr["Content-Type"] = "application/json"
        if cookie: hdr["Cookie"] = cookie
        try:
            conn.request(method, API+leaf, body=None if data is None else json.dumps(data).encode(), headers=hdr)
            response=conn.getresponse()
            payload = response.read()
            return response.status, json.loads(payload) if payload else None, dict(response.getheaders())
        finally:
            conn.close()

    def sign_in(self):
        status, body, headers = self.req("POST","session",{"password":PASSWORD})
        self.assertEqual((status,body),(200,{"authenticated":True}))
        sc = headers["Set-Cookie"]
        for attr in ("Path=/save-api/", "Secure", "HttpOnly", "SameSite=Strict"):
            self.assertIn(attr, sc)
        return sc.split(";",1)[0]

    def test_authentication_origin_and_logout(self):
        self.assertEqual(self.req("GET","worlds")[0],401)
        self.assertEqual(self.req("PUT","worlds/test",{})[0],401)
        self.assertEqual(self.req("POST","session",{"password":PASSWORD},origin="https://another.example.test")[0],403)
        self.assertEqual(self.req("GET","session",host="another.example.test")[0],421)
        self.assertEqual(self.req("POST","session",{"password":"incorrect fixture"})[0],401)
        cookie=self.sign_in()
        reply=self.req("GET","session",cookie=cookie)
        self.assertEqual(reply[1],{"authenticated":True,"checkpoint":2})
        self.assertEqual(reply[2]["Cache-Control"],"private, no-store")
        self.assertEqual(self.req("PUT","worlds/test",{},cookie,origin="https://another.example.test")[0],403)
        self.assertEqual(self.req("DELETE","session",cookie=cookie)[0],204)
        self.assertEqual(self.req("GET","worlds",cookie=cookie)[0],401)

    def test_two_devices_round_trip_and_conflict(self):
        device_a=self.sign_in()
        device_b=self.sign_in()
        a_start=json.loads(example(450,120))
        a_start["birth"]=a_start["heat"]  # same length; values are opaque 16-bit stamps
        a_start["random"]=[0xFFFFFFFF,0x80000000,250]
        a_start["weather"]=[1,0,0,0]+[0,0,0,0,0,0]*(29*29)
        self.assertEqual(self.req("PUT","worlds/world1",{"name":"温室","snapshot":a_start,"expectedRevision":0},device_a)[1],{"revision":1})
        self.assertEqual(self.req("GET","worlds/world1",cookie=device_b)[1],{"revision":1,"snapshot":a_start})
        legacy=json.loads(example(450,140))
        self.assertEqual(self.req("PUT","worlds/world1",{"name":"旧客户端","snapshot":legacy,"expectedRevision":1},device_b)[0],409)
        self.assertEqual(self.req("GET","worlds/world1",cookie=device_b)[1],{"revision":1,"snapshot":a_start})
        def upload(token,tick):
            snap={**a_start,"ticks":tick}
            return self.req("PUT","worlds/world1",{"name":"温室","snapshot":snap,"expectedRevision":1},token)
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            responses=[t.result() for t in (pool.submit(upload,device_a,300),pool.submit(upload,device_b,400))]
        self.assertCountEqual([r[0] for r in responses],[200,409])
        self.assertEqual(next(r[1] for r in responses if r[0]==409)["currentRevision"],2)
        self.assertEqual(json.loads(self.server.store.backup("world1")),a_start)
        self.assertEqual(self.req("GET","worlds",cookie=device_b)[1]["worlds"][0]["name"],"温室")

if __name__ == "__main__": unittest.main()
