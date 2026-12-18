#!/usr/bin/env python3
"""Cloud-side Sandspiel observer follower. Never contacts the private device."""
import argparse, base64, concurrent.futures, hashlib, io, json, os, pathlib, re
import stat, struct, sys, tempfile, time, urllib.error, urllib.parse, urllib.request, zipfile

REPO="SeptYagu/sandspiel"
API=f"https://api.github.com/repos/{REPO}"
SITE="https://sandspiel.yagu1.us.ci/"
FORMAL="uz801-release.yml"
WF=".github/workflows/uz801-bounded-arm-pilot.yml"
CODE=pathlib.Path(__file__).resolve().parent
CODE_PATH="experiments/uz801-pilot/"
CANDIDATE_FILES=("driver.rs","uzpilot_checkpoint.rs","uzpilot_governor.rs","verify.py","verify_resume.py","verify15.py","ci_unpaced.in","OPERATING.md")
SRC=re.compile(r"[0-9a-f]{40}")
SHA=re.compile(r"[0-9a-f]{64}")
REL=re.compile(r"[A-Za-z0-9_][A-Za-z0-9_./ -]{0,299}")
MAX_ARCHIVE=8*1024*1024
PILOT_ARTIFACT="uz801-arm64-guarded-observer-"
MIGRATION_ARTIFACT="uz801-observer-migration-"
KEEP=32
COOLDOWN=3600
AGENT="Sandspiel-Observer-Follow/1.0"

class Safety(ValueError): pass
def require(ok, explanation):
    if not ok: raise Safety(explanation)
def digest(data):return hashlib.sha256(data).hexdigest()
def git_blob(data):return hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()
def exact(text,pattern,field):
    require(isinstance(text,str) and pattern.fullmatch(text) is not None,f"invalid {field}")
    return text
def canonical(data):
    return (json.dumps(data,sort_keys=True,separators=(",",":"))+"\n").encode()
def relpath(path):
    return bool(REL.fullmatch(path)) and all(x not in ("",".","..",".git") for x in path.split("/"))
def bounded(req,maxbytes):
    with req as f:
        data=f.read(maxbytes+1)
    require(len(data)<=maxbytes,"HTTP payload larger than allowed")
    return data

class NoCrossHostCredential(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,req,fp,code,msg,headers,newurl):
        dst=urllib.parse.urlsplit(newurl)
        src=urllib.parse.urlsplit(req.full_url)
        require(dst.scheme=="https" and dst.username is None and dst.password is None,"untrusted redirect")
        if dst.hostname!=src.hostname:
            # Auth is sent to GitHub only, never object storage or another host.
            require(src.hostname=="api.github.com" and dst.hostname and
                (dst.hostname.endswith(".blob.core.windows.net") or dst.hostname.endswith(".actions.githubusercontent.com")),"untrusted GitHub download host")
            req.remove_header("Authorization")
        return super().redirect_request(req,fp,code,msg,headers,newurl)

class GitHub:
    def __init__(self,token=None):
        self.token=token
        self.opener=urllib.request.build_opener(NoCrossHostCredential())
    def get(self,path,missing=False):
        return self.call(path,missing=missing)
    def call(self,path,body=None,missing=False,maxbytes=4*1024*1024,raw=False):
        require(path.startswith("/") and not path.startswith("//"),"invalid GitHub API path")
        headers={"Accept":"application/vnd.github+json","User-Agent":AGENT,"X-GitHub-Api-Version":"2022-11-28"}
        if self.token:headers["Authorization"]="Bearer "+self.token
        if body is not None:
            require(self.token,"GitHub write needs explicitly supplied ephemeral GH_TOKEN")
            headers["Content-Type"]="application/json"
        q=urllib.request.Request(API+path,data=None if body is None else canonical(body),headers=headers)
        try:
            data=bounded(self.opener.open(q,timeout=14),maxbytes)
        except urllib.error.HTTPError as e:
            if missing and e.code==404:return None
            raise
        return data if raw else json.loads(data)
    def public(self,path,maxbytes):
        require(relpath(path),"invalid public path")
        headers={"Cache-Control":"no-cache","Pragma":"no-cache","User-Agent":AGENT,"Accept-Encoding":"identity"}
        return bounded(self.opener.open(urllib.request.Request(SITE+urllib.parse.quote(path),headers=headers),timeout=10),maxbytes)
    def run_artifacts(self,run):
        return self.get(f"/actions/runs/{run}/artifacts?per_page=100")["artifacts"]

def get_ref(api,branch):
    row=api.get("/git/ref/heads/"+urllib.parse.quote(branch,safe="/"),missing=True)
    return None if row is None else exact(row["object"]["sha"],SRC,"branch commit")
def get_git(api,sha):
    return api.get("/git/commits/"+exact(sha,SRC,"GitHub commit SHA"))
def git_tree(api,sha):
    tree_sha=exact(get_git(api,sha)["tree"]["sha"],SRC,"tree object")
    tree=api.get(f"/git/trees/{tree_sha}?recursive=1")
    require(not tree.get("truncated"),"incomplete GitHub tree")
    return tree_sha,{f["path"]:f for f in tree["tree"] if f["type"]!="tree"}
def passed_run(api,workflow,source,branch,step_names=()):
    url=f"/actions/workflows/{urllib.parse.quote(workflow)}/runs?head_sha={source}&branch={urllib.parse.quote(branch,safe='')}&event=push&per_page=30"
    runs=api.get(url)["workflow_runs"]
    for r in runs:
        if any((r.get("head_sha")!=source,r.get("head_branch")!=branch,r.get("event")!="push",
                r.get("status")!="completed",r.get("conclusion")!="success",
                r.get("head_repository",{}).get("full_name")!=REPO)):
            continue
        jobs=api.get(f'/actions/runs/{r["id"]}/jobs?filter=latest&per_page=100')["jobs"]
        steps={s["name"] for j in jobs if j.get("conclusion")=="success" for s in j.get("steps",[]) if s.get("conclusion")=="success"}
        if set(step_names)<=steps:return r
    return None

def validate_equivalence(tree,read_bytes):
    require("build-commit.txt" in tree and "index.html" in tree and len(tree)<=256,"static tree missing or unbounded")
    require(sum(f.get("size",MAX_ARCHIVE+1) for f in tree.values())<=32*1024*1024,"static tree aggregate exceeds limit")
    def one(kv):
        p,f=kv
        require(relpath(p) and f["type"]=="blob" and f["mode"]=="100644" and 0<=f["size"]<=8*1024*1024,"non-static dist item")
        body=read_bytes(p,f["size"])
        require(len(body)==f["size"] and git_blob(body)==f["sha"],"public bytes unequal to dist: "+p)
        return p,f["sha"]
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        pairs=list(pool.map(one,sorted(tree.items())))
    return len(pairs),digest(canonical(pairs))

def release(api,ledger,new_file=None,expected=None,archived_dist=None):
    def retrieve(p,n):
        if new_file is None:return api.public(p,n)
        require(relpath(p),"invalid capture path")
        with (new_file/p).open("rb") as f:return f.read(n+1)
    mark=retrieve("build-commit.txt",96)
    source=exact(mark.decode("ascii").strip(),SRC,"public build-commit.txt")
    if expected:require(source==expected,"public marker differs from expected")
    dist=archived_dist or get_ref(api,"uz801-dist")
    require(dist,"uz801-dist absent")
    tree_sha,files=git_tree(api,dist)
    data=retrieve("build-commit.txt",96)
    require(git_blob(data)==files.get("build-commit.txt",{}).get("sha"),"latest dist marker disagrees with public")
    r=passed_run(api,FORMAL,source,"master",("Validate static output","Browser smoke test","Publish static build branch"))
    require(r,"official exact-source build/publish has not completed successfully")
    old=ledger.get("releases",{}).get(source,{}).get("release")
    if old and old.get("dist")==dist and old.get("tree")==tree_sha and not new_file:
        count,match=old["count"],old["public_blob_manifest"]
    else:
        count,match=validate_equivalence(files,retrieve)
    require(retrieve("build-commit.txt",96)==mark,"public marker changed while verifying")
    return {"source":source,"dist":dist,"tree":tree_sha,"official_run":r["id"],"count":count,"public_blob_manifest":match,"archived":new_file is not None}

def entries(source,branch):
    exact(source,SRC,"official source SHA")
    workflow=(CODE.parent.parent/WF).read_text(encoding="utf-8")
    workflow,n=re.subn(r"(?m)^  push:\n    branches: \[[^\]\n]+\]",f"  push:\n    branches: [{branch}]",workflow)
    require(n==1,"candidate must trigger on one experiment branch only")
    workflow,n=re.subn(r"(?m)^          BASE=[0-9a-f]{40}$",f"          BASE={source}",workflow)
    require(n==1 and "Publish static build branch" not in workflow and "contents: write" not in workflow,
            "template has missing baseline or write/deploy permission")
    out={WF:workflow}
    for name in CANDIDATE_FILES:
        out[CODE_PATH+name]=(CODE/name).read_text(encoding="utf-8")
    out[CODE_PATH+"verify.py"]=re.sub(r"boot\['engine'\]=='[0-9a-f]{40}'","boot['engine']==os.environ['SAND_OBSERVER_SOURCE']",out[CODE_PATH+"verify.py"])
    return out

def lease_branch(api,rel,apply):
    source=rel["source"]
    branch="dot/uz801-observer-follow-"+source
    files=entries(source,branch)
    manifest=digest(canonical({p:git_blob(v.encode()) for p,v in files.items()}))
    current=get_ref(api,branch)
    source_commit=get_git(api,source)
    basetree=exact(source_commit["tree"]["sha"],SRC,"upstream tree")
    if current is None and not apply:
        return {"branch":branch,"source_tree":basetree,"template_manifest":manifest,"status":"pending_branch","overlays":list(files)}
    if current is None:
        require(not rel["archived"],"archived evidence is dry-run only")
        require(api.public("build-commit.txt",96).decode().strip()==source,"public release changed before branch creation")
        tree=api.call("/git/trees",{"base_tree":basetree,"tree":[{"path":p,"mode":"100644","type":"blob","content":v} for p,v in files.items()]})["sha"]
        # Same parent, overlays, message, date and local synthetic author => same commit after retry.
        who={"name":"Sandspiel observer follow","email":"observer@example.invalid","date":source_commit["author"]["date"]}
        new=api.call("/git/commits",{"message":f"Observer only: follow verified public source {source}","parents":[source],"tree":tree,"author":who,"committer":who})["sha"]
        try:api.call("/git/refs",{"ref":"refs/heads/"+branch,"sha":new})
        except urllib.error.HTTPError as e:
            if e.code!=422:raise
        current=get_ref(api,branch)
        require(current==new,"branch creation raced with nonidentical tree")
    head=get_git(api,current)
    require([p["sha"] for p in head["parents"]]==[source],"experiment branch not derived directly from verified public source")
    _,prev=git_tree(api,source)
    _,cur=git_tree(api,current)
    expected={k:(v["sha"],v["mode"],v["type"]) for k,v in prev.items()}
    expected.update({p:(git_blob(v.encode()),"100644","blob") for p,v in files.items()})
    require(expected=={k:(v["sha"],v["mode"],v["type"]) for k,v in cur.items()},
            "experiment branch tree or checked template differs; no force push or duplicate")
    return {"branch":branch,"build":current,"source_tree":basetree,"template_manifest":manifest,"status":"branch_verified"}

def validated_zip(data,zipsha):
    require(digest(data)==exact(zipsha,SHA,"artifact ZIP digest"),"artifact transport hash mismatch")
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        infos=z.infolist()
        require(3<=len(infos)<=24 and sum(i.file_size for i in infos)<=16*1024*1024,"archive bounds exceeded")
        blobs={}
        for i in infos:
            require(re.fullmatch(r"[A-Za-z0-9._-]+",i.filename) and i.filename not in blobs and
                stat.S_IFMT(i.external_attr >> 16) in (0,stat.S_IFREG) and not i.is_dir(),"unsafe artifact path/type")
            blobs[i.filename]=z.read(i)
    hashes=blobs.get("SHA256SUMS",b"").decode("ascii").splitlines()
    checked=set()
    for h in hashes:
        sha,p=h.split("  ",1)
        require(p!="SHA256SUMS" and p not in checked and p in blobs and digest(blobs[p])==sha,"artifact content checksum mismatch")
        checked.add(p)
    require(checked==set(blobs)-{"SHA256SUMS"},"artifact contains unverified files")
    return blobs

def elf_arm64(data):
    require(data[:6]==b"\x7fELF\x02\x01" and len(data)>64 and struct.unpack_from("<H",data,18)[0]==183,"not a little-endian AArch64 ELF")
    off=struct.unpack_from("<Q",data,32)[0]
    size,count=struct.unpack_from("<HH",data,54)
    require(size==56 and 1<=count<=30 and off+size*count<=len(data),"invalid program headers")
    interpreters=[]
    for p in range(off,off+size*count,size):
        if struct.unpack_from("<I",data,p)[0]==3:
            start=struct.unpack_from("<Q",data,p+8)[0]
            n=struct.unpack_from("<Q",data,p+32)[0]
            interpreters.append(data[start:start+n])
    require(interpreters==[b"/lib/ld-linux-aarch64.so.1\0"],"wrong system interpreter")

def artifact_data(api,a,path=None):
    alg,zipsha=a["digest"].split(":",1)
    require(alg=="sha256" and not a.get("expired") and 0<a["size_in_bytes"]<=MAX_ARCHIVE,"expired or oversized artifact")
    data=(path.read_bytes() if path else api.call(f'/actions/artifacts/{a["id"]}/zip',maxbytes=MAX_ARCHIVE,raw=True))
    require(len(data)==a["size_in_bytes"],"artifact length mismatch")
    return data,validated_zip(data,zipsha)

def follow_candidate(api,rel,branch,artifact_path=None,known_run=None,known_build=None):
    build=known_build or branch.get("build")
    if not build:return None,None
    if known_run:
        run=api.get(f"/actions/runs/{known_run}")
        require(run["head_sha"]==build and run["status"]=="completed" and run["conclusion"]=="success" and
                run["head_repository"]["full_name"]==REPO and run["head_branch"]=="dot/uz801-observer-263-15tps","wrong known archived experiment run")
    else:
        run=passed_run(api,pathlib.PurePosixPath(WF).name,build,branch["branch"],
            ("Verify engine source and build isolated binary (no WASM or deployment)",
             "Exercise ARM workload, stop guards and deterministic replay",
             "Verify exact serialized state across model days in disposable CI-only binary"))
        if not run:return None,None
    all_matching=[a for a in api.run_artifacts(run["id"]) if a["name"]==PILOT_ARTIFACT+build and not a["expired"]]
    require(len(all_matching)==1,"wrong or ambiguous ARM artifact")
    a=all_matching[0]
    require(a.get("workflow_run",{}).get("head_sha")==build,"ARM artifact head mismatch")
    data,b=artifact_data(api,a,artifact_path)
    require(b["ENGINE_SHA"].decode().strip()==rel["source"] and b["BUILD_SHA"].decode().strip()==build,"artifact exact source/build mismatch")
    compat=exact(b["COMPAT_ID"].decode().strip(),SHA,"compatibility ID")
    elf=b["sand-observe"]
    elf_arm64(elf)
    require(b"exact checkpoint parity" in b["rate-pressure-evidence.txt"] and b"no ticks repaid" in b["rate-pressure-evidence.txt"] and
        b"exact cloud checkpoint parity" in b["exact-day-rollover.txt"],"expected observer checks are absent")
    libc=re.findall(rb"Name: GLIBC_([0-9]+)\.([0-9]+)",b["elf.txt"])
    require(libc and max((int(a),int(m)) for a,m in libc)<=(2,41),"requires newer glibc than verified UZ801")
    return {"id":a["id"],"run":run["id"],"build":build,"source":rel["source"],"zip":a["digest"],"binary_sha256":digest(elf),"compat":compat},data

MIGRATION_CHECKS={
    "old_restore_exact","old_state_fields_preserved","cross_tick_parity",
    "real_fixture_round_trip","invalid_input_preserved","output_checkpoint_decodes"}
def migration_gate(api,artifact_id,old,new,prior_tick,migration_zip=None):
    # Allow an independently tested and pinned candidate, not a text assertion.
    art=api.get(f"/actions/artifacts/{artifact_id}")
    build=exact(art["workflow_run"]["head_sha"],SRC,"migration CI build")
    require(art["name"]==MIGRATION_ARTIFACT+build,"wrong migration artifact type")
    run=api.get(f'/actions/runs/{art["workflow_run"]["id"]}')
    require(run.get("head_sha")==build and run.get("head_repository",{}).get("full_name")==REPO and
        run.get("head_branch")==f'dot/uz801-observer-migrate-{new["source"]}' and run.get("event")=="push" and
        run.get("status")=="completed" and run.get("conclusion")=="success","migration not from pinned successful isolated Actions")
    jobs=api.get(f'/actions/runs/{run["id"]}/jobs?filter=latest&per_page=100')["jobs"]
    require(any(j["conclusion"]=="success" and any(s["name"]=="Verify paired observer migration" and s["conclusion"]=="success" for s in j.get("steps",[])) for j in jobs),"independent migration checks not verified")
    _,b=artifact_data(api,art,migration_zip)
    m=json.loads(b["MIGRATION.json"])
    require(m["schema"]==1 and m["old_compat"]==old and m["new_compat"]==new["compat"] and
        m["new_source"]==new["source"] and m["new_build"]==new["build"] and
        m["checks"]=={k:True for k in MIGRATION_CHECKS} and m["tested_tick"]>0 and
        m["fixture"] in ("riverbend-meadow-v1","fixed-mixed-shore-v1") and m["preserved"]==
        ["grid","cells","temperature","birth_stamps","tick","rng","weather","seed_bank","animal_births","animal_deaths"],
        "migration manifest fails preservation/lineage gates")
    elf_arm64(b["checkpoint-migrate"])
    # No converter execution on device or in this controller. Receiver must verify
    # untouched old SHA, output metadata and tick with the new observer --check-state.
    return {"status":"migration_candidate_only","tested_tick":m["tested_tick"],"expected_live_tick":prior_tick,"fixture":m["fixture"],
            "converter_sha256":digest(b["checkpoint-migrate"]),"artifact":artifact_id,"run":run["id"]}

def deployment_gate(candidate,active_compat,ledger_entry):
    if not candidate:return "waiting_for_arm"
    if active_compat is None:return "not_active_or_state_unknown"
    if active_compat!=candidate["compat"]:return "blocked_incompatible_checkpoint"
    if ledger_entry.get("deployment_attempted_utc") is not None:return "deployment_already_attempted"
    return "ready_for_root_preflight"

def atomic(path,data):
    require(path.parent.is_dir(),"state parent directory missing")
    require(not path.is_symlink(),"refusing symlink state/data destination")
    with tempfile.NamedTemporaryFile(dir=path.parent,prefix=".observer-follow-",delete=False) as f:
        temp=pathlib.Path(f.name)
        try:
            f.write(data);f.flush();os.fsync(f.fileno());f.close()
            os.replace(temp,path)
            fd=os.open(path.parent,os.O_RDONLY|os.O_DIRECTORY)
            try:os.fsync(fd)
            finally:os.close(fd)
        finally:temp.unlink(missing_ok=True)

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--expect-source",type=lambda x:exact(x,SRC,"expected source"))
    p.add_argument("--ledger",type=pathlib.Path,required=True)
    p.add_argument("--apply",action="store_true",help="create/reuse isolated experiment branch using ephemeral GH_TOKEN")
    p.add_argument("--record",action="store_true",help="update private cloud ledger; explicit only")
    p.add_argument("--active-source",type=lambda x:exact(x,SRC,"source reported by active unit"))
    p.add_argument("--active-compat",type=lambda x:exact(x,SHA,"active checkpoint compatibility ID"))
    p.add_argument("--export-zip",type=pathlib.Path,help="write only a fully verified candidate ZIP")
    p.add_argument("--mark-deploy-attempt",action="store_true",help="root leases a single attempt only for ready_for_root_preflight")
    p.add_argument("--plan-json",action="store_true",help="emit authenticated GitHub connector tree/commit/ref plan (no writes)")
    p.add_argument("--archived-public",type=pathlib.Path,help="dry-run-only saved actual byte capture")
    p.add_argument("--archived-dist",type=lambda x:exact(x,SRC,"archived dist commit"))
    p.add_argument("--artifact-zip",type=pathlib.Path,help="connector-fetched ZIP, still verified against Actions digest")
    p.add_argument("--known-v263-arm",action="store_true",help="dry-run against independently verified existing v263 artifact and captured public bytes")
    p.add_argument("--migration-artifact",type=int)
    p.add_argument("--migration-zip",type=pathlib.Path)
    p.add_argument("--checkpoint-tick",type=int)
    args=p.parse_args()
    require(bool(args.archived_public)==bool(args.archived_dist),"provide both fixed capture and its dist commit")
    require(not args.archived_public or not (args.apply or args.record or args.export_zip or args.mark_deploy_attempt),
            "archived capture cannot create branches, record state or authorize device changes")
    require(not args.known_v263_arm or args.archived_public,"known v263 artifact is a dry-run fixture")
    require(not args.mark_deploy_attempt or args.record,"explicit record required for deployment lease")
    token=os.getenv("GH_TOKEN") or os.getenv("GITHUB_TOKEN")
    require(not args.apply or token,"write mode needs GitHub authentication in this process, no token persisted")
    api=GitHub(token)
    # One scheduler worker must own the ledger. Lock the state parent directory
    # (no temporary lock persists) and validate the previous record before I/O.
    import fcntl
    fd=os.open(args.ledger.parent,os.O_RDONLY|os.O_DIRECTORY)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
        require(not args.ledger.is_symlink(),"refusing ledger symlink")
        if args.ledger.exists():
            require(args.ledger.is_file() and args.ledger.stat().st_size<=300_000,"invalid/unbounded ledger")
            ledger=json.loads(args.ledger.read_bytes())
            require(ledger.get("version")==1 and isinstance(ledger.get("releases"),dict),"invalid ledger schema")
        else:ledger={"version":1,"releases":{}}
        rel=release(api,ledger,args.archived_public,args.expect_source,args.archived_dist)
        already_active=args.active_source==rel["source"] and not rel["archived"]
        require(not already_active or args.active_compat,"verified active compatibility is required with active source")
        branch={"status":"already_at_verified_source"} if already_active else lease_branch(api,rel,args.apply)
        current=ledger["releases"].get(rel["source"],{})
        if args.known_v263_arm:
            require(rel["source"]=="a276f8cdd584798296f97b66662ea9539b966633","v263 archive source mismatch")
            candidate,data=follow_candidate(api,rel,branch,args.artifact_zip,50384129515,"951416e629cb7dddf7dbb3c74002807bec5f123e")
        else:
            candidate,data=follow_candidate(api,rel,branch,args.artifact_zip)
        now=int(time.time())
        status="already_at_verified_source" if already_active else deployment_gate(candidate,args.active_compat,current)
        if rel["archived"] and status=="ready_for_root_preflight":status="archived_dry_run_only"
        if status=="ready_for_root_preflight" and ledger.get("last_deploy_attempt_utc",0)>now-COOLDOWN:status="deployment_cooldown"
        result={"release":rel,"branch":branch,"candidate":candidate,"status":status}
        if args.migration_artifact is not None:
            require(candidate and args.checkpoint_tick is not None and args.checkpoint_tick>=0 and
                args.migration_artifact>0 and status=="blocked_incompatible_checkpoint","provide current verified tick and mismatched exact candidate")
            result["migration"]=migration_gate(api,args.migration_artifact,args.active_compat,candidate,args.checkpoint_tick,args.migration_zip)
        if args.plan_json and branch["status"]=="pending_branch":
            result["connector"]={"source":rel["source"],"base_tree_sha":branch["source_tree"],"branch":branch["branch"],
                                 "files":entries(rel["source"],branch["branch"])}
        if args.export_zip:
            require(data,"verified candidate ZIP not yet available")
            atomic(args.export_zip,data)
        if args.record:
            current={**current,**result,"seen_utc":now}
            current.pop("connector",None)
            if args.mark_deploy_attempt:
                require(status=="ready_for_root_preflight","cannot lease a blocked deployment")
                require(api.public("build-commit.txt",96).decode().strip()==rel["source"] and get_ref(api,"uz801-dist")==rel["dist"],"release changed before lease")
                current["deployment_attempted_utc"]=now
                ledger["last_deploy_attempt_utc"]=now
            ledger["releases"][rel["source"]]=current
            newest=sorted(ledger["releases"],key=lambda s:ledger["releases"][s]["seen_utc"],reverse=True)
            ledger["releases"]={s:ledger["releases"][s] for s in newest[:KEEP]}
            atomic(args.ledger,canonical(ledger))
        print(json.dumps(result,sort_keys=True))
    finally:os.close(fd)

if __name__=="__main__":
    try: main()
    except (Safety,OSError,KeyError,TypeError,IndexError,ValueError,zipfile.BadZipFile) as e:
        print(json.dumps({"status":"blocked","reason":str(e)}),file=sys.stderr)
        sys.exit(2)
