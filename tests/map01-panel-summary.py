"""Analysis only: aggregate paired frozen-CI rows, preserve failures and zeros."""
import csv
import json
import os
from pathlib import Path
import statistics as stats
import sys

raw, out = map(Path, sys.argv[1:])
counts = {}
structure = {}
failures = []
expected_sha = os.environ.get("GITHUB_SHA")
for sha_file in raw.rglob("sha.txt"):
    if expected_sha and sha_file.read_text().strip() != expected_sha:
        failures.append(f"wrong SHA in {sha_file}")

for file in [*raw.rglob("*.log"), *raw.rglob("initial.jsonl"), *raw.rglob("failures.txt")]:
    for line in file.read_text().splitlines():
        if line.startswith("MAP01_NATIVE_FAIL"):
            failures.append(line)
        if line.startswith(("MAP01_STRUCTURE ", "MAP01_STRUCT_FAIL ")):
            mark, payload = line.split(" ", 1)
            o = json.loads(payload)
            key = (o["size"], o["seed"])
            if mark == "MAP01_STRUCT_FAIL":
                failures.append(f"structure {key}: {o['error']}")
            elif key in structure:
                failures.append(f"duplicate structure {key}")
            else:
                structure[key] = o
        if line.startswith("MAP01_DAY "):
            o = json.loads(line.split(" ", 1)[1])
            key = (o["size"], o["seed"], o["arm"], o["day"])
            if key in counts:
                failures.append(f"duplicate native checkpoint {key}")
            counts[key] = o
            if o["ticks"] != o["day"] * 9600:
                failures.append(f"wrong tick {key}: {o['ticks']}")

def measures(rows):
    first, one, four, last = (rows[day] for day in [0, 1, 4, 12])
    start_seeds = first["startingGrassSeeds"]
    fungal = last["fungalIdentities"]
    return {
        "grass starting seed IDs": start_seeds,
        "grass genuine sprouts d4": four["genuineSproutsByDay4"],
        "grass d4 sprouts still alive d4": four["sameSproutsAlive"],
        "grass d4 sprouts surviving d12": last["sameSproutsAlive"],
        "grass d4 sprouts from starting seeds": four["fromStartingSeeds"],
        "grass d4 original seed sprouts surviving d12": last["sameFromStartingSeedsAlive"],
        "grass original-plant d12 / starting seed percent": 100 * last["sameFromStartingSeedsAlive"] / max(1, start_seeds),
        "grass cells d12": last["grassCells"],
        "tree individuals d12": last["establishedTrees"]["currentIds"],
        "fungal founder IDs d0": first["fungalIdentities"]["founders"],
        "fungal founder IDs still alive d1": one["fungalIdentities"]["aliveFounders"],
        "fungal founder IDs still alive d4": four["fungalIdentities"]["aliveFounders"],
        "fungal founder IDs still alive d12": fungal["aliveFounders"],
        "fungi active cells d1": one["fungi"],
        "fungi active cells d4": four["fungi"],
        "fungi active cells d12": last["fungi"],
        "fungi d12 presence": int(last["fungi"] > 0),
        "fungal natural births by d12": fungal["naturalBorn"],
        "fungal arrivals by d12": fungal["arrivals"],
        "mite active cells d12": last["mites"],
        "mite natural births by d12": last["miteIdentities"]["naturalBorn"],
        "predator active cells d12": last["predators"],
        "predator natural births by d12": last["predatorIdentities"]["naturalBorn"],
        "total water d12": last["water"],
        "total minerals d12": last["minerals"],
        "native elapsed seconds through d12": last["simSeconds"],
    }

expected_keys = set()
pairs = []
raw_keep = []
for size in [300, 450]:
    for suite, n in [("baseline", 16), ("holdout", 8)]:
        for i in range(1, n + 1):
            seed = f"rw2-{suite}-{i:02d}"
            expected_keys.add((size, seed))
            pair = {"size": size, "suite": suite, "seed": seed}
            if (size, seed) not in structure:
                failures.append(f"missing accepted structure {size} {seed}")
            for arm in ["v1", "rich"]:
                rows = {day: counts.get((size, seed, arm, day)) for day in [0, 1, 4, 12]}
                if any(x is None for x in rows.values()):
                    failures.append(f"missing native {size} {seed} {arm}: " + ",".join(
                        str(d) for d, x in rows.items() if x is None))
                    continue
                raw_keep.extend(rows.values())
                pair[arm] = measures(rows)
            if "v1" in pair and "rich" in pair:
                pairs.append(pair)
extra = [key for key in counts if key[:2] not in expected_keys or key[2] not in ("v1", "rich") or key[3] not in (0, 1, 4, 12)]
if extra:
    failures.append(f"unexpected native checkpoints {extra}")

def three(v):
    return [sum(x > 0 for x in v), sum(x == 0 for x in v), sum(x < 0 for x in v)]

def group(size, suite, n):
    selection = [p for p in pairs if p["size"] == size and p["suite"] == suite]
    maps = [o for o in structure.values() if o["size"] == size and o["suite"] == suite]
    g = {"size": size, "suite": suite, "expected": n, "pairs": len(selection), "validStructure": len(maps),
         "classicTwoSeededBanks": sum(all(b["seededBedTouchesLiquid"] > 0 for b in o["arms"][0]["banks"]) for o in maps)}
    g["ratios"] = {}
    for metric in ("water", "minerals", "seedWater", "seedMinerals"):
        ratios = [o["arms"][-1]["surface"][metric] / max(1, o["arms"][0]["surface"][metric]) for o in maps]
        if ratios:
            g["ratios"][metric] = [min(ratios), stats.median(ratios), max(ratios)]
    g["metrics"] = {}
    if selection:
        for metric in selection[0]["v1"]:
            classic = [p["v1"][metric] for p in selection]
            rich = [p["rich"][metric] for p in selection]
            v = [b-a for a, b in zip(classic, rich)]
            g["metrics"][metric] = {"classicTotal": sum(classic), "richTotal": sum(rich), "classicMedian": stats.median(classic),
                                    "richMedian": stats.median(rich), "medianPairedChange": stats.median(v),
                                    "positiveTiedNegative": three(v), "worstPairedChange": min(v)}
        rat = [p["rich"]["native elapsed seconds through d12"] / p["v1"]["native elapsed seconds through d12"] for p in selection]
        g["nativeElapsedRatio"] = {"median": stats.median(rat), "range": [min(rat), max(rat)]}
    return g

groups = [group(s, k, n) for s in [300, 450] for k, n in [("baseline", 16), ("holdout", 8)]]
report = {"sha": expected_sha, "pairs": len(pairs), "nativeCheckpointRows": len(counts), "structurePass": len(structure),
          "failures": failures, "groups": groups, "frozenCandidate": "d3759efe90950edb49bc619f52479d7be3788121"}
(out / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
(out / "raw-native.jsonl").write_text("".join(json.dumps(row) + "\n" for row in raw_keep))
(out / "raw-structure.jsonl").write_text("".join(json.dumps(row) + "\n" for row in structure.values()))
with (out / "pairs.csv").open("w", newline="") as fd:
    writer = csv.writer(fd)
    writer.writerow(["size", "suite", "seed", "metric", "classic", "rich", "richMinusClassic"])
    for pair in pairs:
        for k, a in pair["v1"].items():
            b = pair["rich"][k]
            writer.writerow([pair["size"], pair["suite"], pair["seed"], k, a, b, b-a])

def fmt(v):
    return f"{v:.2f}" if isinstance(v, float) else str(v)

print(f"## MAP-01 frozen enriched wet-bank meadow: {len(pairs)}/48 matched pairs; {len(structure)}/48 valid structures")
print()
print("Classic vs frozen candidate, normal aging, same evolution seed, 115,200 native ticks per board. "
      "Parentage and d4→d12 identities are exact; elapsed time is only a directional CI cost, not hardware throughput. No deploy.")
for g in groups:
    print()
    print(f"### {g['size']} {g['suite']}: {g['pairs']}/{g['expected']} pairs, "
          f"{g['validStructure']}/{g['expected']} rich structures pass "
          f"(classic 2 seeded beds touching water: {g['classicTwoSeededBanks']}/{g['validStructure']})")
    if g["ratios"]:
        print()
        print("Surface rich/classic min / median / max: " + "; ".join(f"{k}: " + " / ".join(map(fmt, v)) for k, v in g["ratios"].items()))
    if not g["metrics"]:
        continue
    t = g["nativeElapsedRatio"]
    print()
    print(f"Native elapsed ratio: median {fmt(t['median'])}, range {fmt(t['range'][0])}–{fmt(t['range'][1])}.")
    print()
    print("| Metric | Classic total / median | Rich total / median | Median paired Δ | + / = / − | Worst paired Δ |")
    print("|---|---:|---:|---:|---:|---:|")
    for k, m in g["metrics"].items():
        print(f"| {k} | {fmt(m['classicTotal'])} / {fmt(m['classicMedian'])} "
              f"| {fmt(m['richTotal'])} / {fmt(m['richMedian'])} | {fmt(m['medianPairedChange'])} "
              f"| {' / '.join(map(str,m['positiveTiedNegative']))} | {fmt(m['worstPairedChange'])} |")
print()
print(f"Coverage/integrity failures: {len(failures)}")
for failure in failures:
    print(f"- {failure}")
if failures or len(pairs) != 48 or len(structure) != 48 or len(counts) != 384:
    sys.exit(1)
