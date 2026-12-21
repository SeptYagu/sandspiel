from pathlib import Path
import json,re,sys
i,o=map(Path,sys.argv[1:])
l=i.read_text()
assert 'test result: ok. 1 passed; 0 failed;' in l
assert len(re.findall(r'(?m)(?:^| )GRASS_HUMUS_GUARD earlier_real_soil_same_owner_actual_mineral_water_transfer$',l))==1
ng=re.findall(r'(?m)^GRASS_HUMUS_NEGATIVE ([a-z_]+) exact_stock$',l)
assert len(ng)==10 and set(ng)==set("cold dry_bed dry_root expired fungus not_grass overheated_root side sterile unstable".split())
o.write_text(json.dumps({"positive":True,"negatives":ng},sort_keys=True)+'\n')
