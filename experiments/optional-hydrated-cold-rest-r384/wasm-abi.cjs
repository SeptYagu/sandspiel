const fs=require('fs'),assert=require('assert');
const a=new WebAssembly.Module(fs.readFileSync(process.argv[2])),b=new WebAssembly.Module(fs.readFileSync(process.argv[3]));
const sort=x=>x.map(v=>JSON.stringify(v)).sort();
const x={imports:sort(WebAssembly.Module.imports(a)),exports:sort(WebAssembly.Module.exports(a))},y={imports:sort(WebAssembly.Module.imports(b)),exports:sort(WebAssembly.Module.exports(b))};
assert.deepStrictEqual(x,y);process.stdout.write(JSON.stringify({actualBothModuleInterfacesEqual:true,actualInterface:x}));
