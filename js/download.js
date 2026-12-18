export function downloadBackup(data) {
  downloadText({...data,type:"application/json"});
}
export function downloadText({filename,text,type}) {
  const url=URL.createObjectURL(new Blob([text],{type}));
  const a=document.createElement("a");
  a.href=url;
  a.download=filename;
  a.hidden=true;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(()=>URL.revokeObjectURL(url),30000);
}
