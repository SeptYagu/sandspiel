const assert=require("node:assert/strict");
const fs=require("node:fs");
const origin="https://sandspiel.yagu1.us.ci/";
function artifact(dir, sha){
  const path=require("node:path");
  const root=path.resolve(dir);
  assert.equal(fs.readFileSync(path.join(root,"build-commit.txt"),"utf8").trim(),sha);
  const types={html:"text/html; charset=utf-8",js:"text/javascript",css:"text/css",wasm:"application/wasm",json:"application/json",png:"image/png",svg:"image/svg+xml",woff2:"font/woff2"};
  return {sha,serve:async route=>{
    const u=new URL(route.request().url());
    if(u.origin+"/"!==origin || route.request().method()!=="GET")return route.abort();
    const pathname=path.resolve(root,"."+u.pathname+(u.pathname.endsWith("/")?"index.html":""));
    if(!pathname.startsWith(root+path.sep)||!fs.existsSync(pathname)||!fs.statSync(pathname).isFile())return route.abort();
    await route.fulfill({path:pathname,contentType:types[path.extname(pathname).slice(1)]||"application/octet-stream"});
  }};
}
module.exports=artifact;
