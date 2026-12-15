const aliases = { Empty:["Eraser","橡皮","擦除"], Mite:["螨","螨蟲"], Fungus:["fungi","菌","真菌"], TreeSeed:["tree seed","树种","樹種"], Organic:["organic matter","有机质","有機質"], Predator:["捕食者"] };
const fold=value=>String(value??"").normalize("NFKC").toLowerCase().trim();
export function filterPalette(groups, info, query){
  const pieces=fold(query).slice(0,80).split(/\s+/).filter(Boolean);
  if(!pieces.length)return groups;
  return groups.map(([en,zh,names])=>
    [en,zh,names.filter(name=>{
      const terms=[name,name.replace(/([a-z])([A-Z])/g,"$1 $2"),info[name]?.zh,en,zh,...(aliases[name]||[])].map(fold).join(" ");
      return pieces.every(piece=>terms.includes(piece));
    })]).filter(([, , names])=>names.length);
}
