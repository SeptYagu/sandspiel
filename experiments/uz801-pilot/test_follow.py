"""Read-only controller tests: filesystem/branch doubles never make a network request."""
import io, pathlib, tempfile, unittest, urllib.error, zipfile
from unittest.mock import patch
import follow as f
SOURCE="a276f8cdd584798296f97b66662ea9539b966633"
DIST="8e922d4925f4d18666f185de4425a5afc3d2c7bc"
HEAD="1"*40
TREE="2"*40
NEXT="3"*40
A="4"*64
B="5"*64

def row(body):
    return {"type":"blob","mode":"100644","size":len(body),"sha":f.git_blob(body)}

class API:
    def __init__(self):
        self.state=None
        self.created=0
        self.good=True
        self.source_tree={"crate/src/lib.rs":row(b"real independent contents in test double")}
        self.stage_tree=None
        self.content={"build-commit.txt":(SOURCE+"\n").encode(),"index.html":b"index"}
        self.official={"id":120,"head_sha":SOURCE,"head_branch":"master","event":"push","status":"completed","conclusion":"success","head_repository":{"full_name":f.REPO}}
    def get(self,path,missing=False):
        if path.startswith("/git/ref/heads/dot/"):
            return {"object":{"sha":self.state}} if self.state else None
        if path.startswith("/git/ref/heads/uz801-dist"):return {"object":{"sha":DIST}}
        if path=="/git/commits/"+SOURCE:
            return {"tree":{"sha":TREE},"author":{"date":"2026-12-18T18:00:00Z"}}
        if path=="/git/commits/"+DIST:return {"tree":{"sha":"7"*40}}
        if path=="/git/commits/"+HEAD:
            return {"tree":{"sha":NEXT},"parents":[{"sha":SOURCE if self.good else DIST}]}
        if path=="/git/trees/7"+"7"*39+"?recursive=1":
            use={k:row(v) for k,v in self.content.items()}
        elif path=="/git/trees/"+TREE+"?recursive=1":use=self.source_tree
        elif path=="/git/trees/"+NEXT+"?recursive=1":use=self.stage_tree
        else:use=None
        if use is not None:return {"truncated":False,"tree":[{"path":k,**v} for k,v in use.items()]}
        if path.startswith("/actions/workflows/"):return {"workflow_runs":[self.official]}
        if path.startswith("/actions/runs/120/jobs"):
            return {"jobs":[{"conclusion":"success","steps":[{"name":n,"conclusion":"success"} for n in
                ("Validate static output","Browser smoke test","Publish static build branch")]}]}
        raise AssertionError(path)
    def public(self,path,n):return self.content[path]
    def call(self,path,data):
        if path=="/git/trees":
            self.stage_tree=dict(self.source_tree)
            self.stage_tree.update({d["path"]:row(d["content"].encode()) for d in data["tree"]})
            return {"sha":NEXT}
        if path=="/git/commits":return {"sha":HEAD}
        if path=="/git/refs":
            self.created+=1;self.state=data["sha"]
            return {}
        raise AssertionError(path)

class FollowTest(unittest.TestCase):
    def test_release_dist_equivalence_completed_or_blocked(self):
        api=API()
        r=f.release(api,{})
        self.assertEqual((r["source"],r["dist"],r["count"]),(SOURCE,DIST,2))
        api.official["conclusion"]="failure"
        with self.assertRaisesRegex(f.Safety,"official"):
            f.release(api,{})
        api.official["conclusion"]="success"
        public=api.public
        api.public=lambda p,n:public(p,n) if p!="index.html" else b"modified"
        with self.assertRaisesRegex(f.Safety,"public bytes"):
            f.release(api,{})
        with self.assertRaisesRegex(f.Safety,"marker differs"):
            f.release(api,{},expected=DIST)
    def test_poll_then_branch_retry_no_duplicates_no_force(self):
        api=API()
        rel={"source":SOURCE,"archived":False}
        dry=f.lease_branch(api,rel,False)
        self.assertEqual(dry["status"],"pending_branch")
        self.assertEqual(api.created,0)
        one=f.lease_branch(api,rel,True)
        self.assertEqual(one["build"],HEAD)
        self.assertEqual(f.lease_branch(api,rel,True),one)
        self.assertEqual(api.created,1)
        api.good=False
        with self.assertRaisesRegex(f.Safety,"derived directly"):
            f.lease_branch(api,rel,True)
        api.good=True
        api.stage_tree["crate/src/lib.rs"]=row(b"tampered")
        with self.assertRaisesRegex(f.Safety,"differs"):
            f.lease_branch(api,rel,True)
        self.assertEqual(api.created,1)
    def test_race_keeps_exact_branch_only(self):
        api=API()
        rel={"source":SOURCE,"archived":False}
        call=api.call
        def race(p,body):
            if p!="/git/refs":return call(p,body)
            call(p,body)
            raise urllib.error.HTTPError("https://api.github.com",422,"already exists",{},None)
        api.call=race
        self.assertEqual(f.lease_branch(api,rel,True)["build"],HEAD)
        self.assertEqual(api.created,1)
    def test_archive_paths_and_hashes(self):
        def pack(unsafe=None):
            s=io.BytesIO()
            with zipfile.ZipFile(s,"w") as z:
                files={"ENGINE_SHA":b"same source","sand-observe":b"elf"}
                if unsafe:files[unsafe]=b"other"
                for p,b in files.items():z.writestr(p,b)
                z.writestr("SHA256SUMS","\n".join(f"{f.digest(b)}  {p}" for p,b in files.items()))
            return s.getvalue()
        good=pack()
        self.assertEqual(f.validated_zip(good,f.digest(good))["sand-observe"],b"elf")
        with self.assertRaisesRegex(f.Safety,"transport hash"):
            f.validated_zip(good,A)
        bad=pack("../outside")
        with self.assertRaisesRegex(f.Safety,"unsafe artifact"):
            f.validated_zip(bad,f.digest(bad))
    def test_checkpoint_gate_requires_positive_metadata(self):
        self.assertEqual(f.deployment_gate({"compat":A},B,{}),"blocked_incompatible_checkpoint")
        self.assertEqual(f.deployment_gate({"compat":A},None,{}),"not_active_or_state_unknown")
        self.assertEqual(f.deployment_gate({"compat":A},A,{}),"ready_for_root_preflight")
        self.assertEqual(f.deployment_gate({"compat":A},A,{"deployment_attempted_utc":44}),"deployment_already_attempted")
        self.assertEqual(f.deployment_gate(None,A,{}),"waiting_for_arm")
    def test_migration_evidence_not_an_override(self):
        m={"schema":1,"old_compat":A,"new_compat":B,"new_source":SOURCE,"new_build":HEAD,"checks":{k:True for k in f.MIGRATION_CHECKS},
            "tested_tick":4000,"fixture":"riverbend-meadow-v1","preserved":
            ["grid","cells","temperature","birth_stamps","tick","rng","weather","seed_bank","animal_births","animal_deaths"]}
        class Mig:
            def get(self,path):
                if path=="/actions/artifacts/2":
                    return {"name":f.MIGRATION_ARTIFACT+HEAD,"workflow_run":{"head_sha":HEAD,"id":3}}
                if path=="/actions/runs/3":
                    return {"id":3,"head_sha":HEAD,"head_repository":{"full_name":f.REPO},"head_branch":"dot/uz801-observer-migrate-"+SOURCE,
                        "event":"push","status":"completed","conclusion":"success"}
                if path.startswith("/actions/runs/3/jobs"):
                    return {"jobs":[{"conclusion":"success","steps":[{"name":"Verify paired observer migration","conclusion":"success"}]}]}
                raise AssertionError(path)
        new={"compat":B,"source":SOURCE,"build":HEAD}
        def archive(*args):return None,{"MIGRATION.json":f.canonical(m),"checkpoint-migrate":b"test double"}
        with patch.object(f,"artifact_data",archive),patch.object(f,"elf_arm64",lambda _:None):
            self.assertEqual(f.migration_gate(Mig(),2,A,new,3333)["status"],"migration_candidate_only")
            m["checks"]["old_state_fields_preserved"]=False
            with self.assertRaisesRegex(f.Safety,"preservation"):
                f.migration_gate(Mig(),2,A,new,3333)
    def test_atomic_roundtrip_no_temp_or_link_overwrite(self):
        with tempfile.TemporaryDirectory() as d:
            root=pathlib.Path(d)
            state=root/"state.json"
            f.atomic(state,b"1")
            f.atomic(state,b"2")
            self.assertEqual(state.read_bytes(),b"2")
            self.assertEqual(list(root.iterdir()),[state])
            other=root/"other"
            other.symlink_to(state)
            with self.assertRaisesRegex(f.Safety,"symlink"):
                f.atomic(other,b"3")
            self.assertEqual(state.read_bytes(),b"2")

if __name__=="__main__": unittest.main()
