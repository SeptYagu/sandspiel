// Static fixture only. No production import, simulation hooks or background refill.
// Coordinate / species packing is identical to the worldgen cell buffer: (x*N+y)*4.
const id = { Empty: 0, Wall: 1, Water: 3, Stone: 13, Soil: 22 };

function terrainStream(seed) {
  let x = 2166136261;
  for (const b of new TextEncoder().encode(seed + "/map02/terraced-pools/terrain/1"))
    x = Math.imul(x ^ b, 16777619);
  return () => {
    x = (x + 0x6d2b79f5) >>> 0;
    let t = Math.imul(x ^ (x >>> 15), x | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function terracedFixture(n, seed) {
  if (![300, 450].includes(n) || typeof seed !== "string" || !seed.trim() || seed.length > 80)
    throw RangeError("Invalid MAP-02 preview recipe");
  const rng = terrainStream(seed), between = (lo, hi) => Math.round(n * (lo + (hi-lo)*rng()));
  const mirror = rng() < .5;
  // Positive y is down. Lower more sheltered basin has a deeper waterline.
  const upper = between(.47, .53), lower = upper + between(.05, .105);
  const crest = upper - between(.011, .022);
  const divide = between(.43, .56), shoulder = between(.013, .026);
  const a = between(.08,.13), b = divide - between(.063,.078);
  const c = divide + between(.063,.080), d = between(.86,.92);
  const shelf = between(.028,.041);
  const floorA = upper + between(.028,.059), floorB = lower + between(.023,.055);
  // Each basin has a genuinely gently sloping shore; a short shelf remains
  // submerged 1–3 cells. Outer ridges are higher than the interior spillway.
  const knots = [
    [0, crest-between(.07,.11)], [a, upper-1], [a+2, upper+2],
    [a+2+shelf,upper+2], [a+2+shelf+between(.018,.030),floorA],
    [b-between(.028,.043),floorA], [b,upper], [divide-shoulder,crest],
    [divide+shoulder,crest], [c,lower], [c+between(.035,.052),floorB],
    [d-shelf-between(.042,.06),floorB], [d-shelf,lower+2],
    [d-2,lower+2], [d,lower-1], [n-1,crest-between(.065,.10)]
  ];
  for(let i=1;i<knots.length;i++)
    if(knots[i][0] <= knots[i-1][0]) throw Error("overlapping terrain knots");
  const cells = new Uint8Array(4*n*n);
  for(let u=0,k=0;u<n;u++) {
    while (u > knots[k+1][0]) k++;
    const [lx,ly] = knots[k], [rx,ry] = knots[k+1];
    const ground=Math.round(ly+(ry-ly)*(u-lx)/(rx-lx)), line = u < divide ? upper : lower;
    const x=mirror?n-1-u:u;
    const topsoil=Math.max(3,Math.round(n*(.035+.012*(1+Math.cos(2*Math.PI*u/n)))));
    for(let y=Math.min(line,ground);y<n;y++) {
      const i=(x*n+y)*4;
      cells[i]=y===n-1?id.Wall:y<ground?id.Water:y-ground<topsoil?id.Soil:id.Stone;
      if(cells[i]===id.Soil) { cells[i+1]=3; cells[i+2]=ground>line?5:2; }
    }
  }
  // Intentionally no layout metadata: the inspector must infer the terrain.
  return cells;
}
