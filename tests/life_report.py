"""Recheck segment chains before publishing the reference-basin diagnostics."""
from collections import Counter, defaultdict
import csv
import hashlib
import json
import os
from pathlib import Path

DAY = 9600
DAYS = (10, 20, 30, 40, 50)
ENDS = (137, DAY + 137, *(d * DAY for d in DAYS))
SEEDS = [[16, 73, 191, 1, 2], [3, 4, 5, 6, 7], [8, 9, 10, 11, 12], [13, 14, 15, 17, 18]]
SEASONS = ["spring", "summer", "autumn", "winter"]
TARGET = {"Mite": 79920, "Predator": 160560, "Plant": 390960, "Seed": 1036080,
          "TreeSeed": 2303280, "Fungus": 39600, "TreeStem": 5068080}


def classify_cohort(records, idx, start, cell_count):
    record = records[idx]
    parent, species = record["parent"], record["species"]
    origin = record.get("residual_tree_origin")
    if parent is not None:
        assert 0 <= parent < idx
        ordinary = records[parent]
        assert ordinary["birth"] <= record["birth"]
        assert ordinary["finish"] is None or ordinary["finish"][0] >= record["birth"]
    if origin is not None:
        # Keep the real post-whole-death physical origin distinct; it is
        # neither an ordinary parent link nor an opening or natural arrival.
        assert parent is None and not record["arrival"] and species == "TreeSeed"
        owner = origin["owner"]
        assert 0 <= owner < idx and record["birth"] > start
        whole = records[owner]
        assert whole["species"] == "TreeStem" and whole["finish"] is not None
        assert whole["finish"] == origin["whole_finish"]
        assert whole["birth"] <= record["birth"] and whole["finish"][0] < record["birth"]
        assert 0 <= origin["source"] < cell_count and 0 <= origin["destination"] < cell_count
        parts = origin["source_owner_parts"]
        assert len(parts) == 3 and parts[0] > 0 and (parts[1] == 0 or parts[2] == 0)
        cell = origin["source_cell"]
        assert cell["species"] == "TreeLeaf" and (cell["rb"] & 15) >= 2 and (cell["rb"] >> 4) >= 2
        return "residual-tree-origin", origin
    if record["arrival"]:
        assert record["birth"] > start
        if parent is not None:
            assert records[parent]["arrival"] and records[parent]["species"] in ("Seed", "TreeSeed")
            assert records[parent]["finish"] == [record["birth"], "Germinated"]
        return "arrivals", None
    if parent is None:
        assert record["birth"] == start
        return "founders", None
    return "offspring", None


def read_chain(root, sha, season, seed, arm):
    path = root / f"{season}-{seed}-{arm}"
    run = None
    records = []
    for i, elapsed in enumerate(ENDS):
        data = (path / f"{i}.json").read_bytes()
        part = json.loads(data)
        if run is None:
            run = part["run"]
            assert run["sha"] == sha and run["rules"] == "basin-v5"
            assert (run["season"], run["seed"], run["no_expiry"]) == (season, seed, bool(arm))
            assert run["start"] == season * 10 * DAY
            previous = run["initial"]
        assert part["index"] == i and part["run"] == run and part["previous"] == previous
        previous = hashlib.sha256(data).hexdigest()
        assert previous == (path / f"{i}.sha256").read_text()
        state = part["state"]
        assert state["ticks"] == run["start"] + elapsed
        trial = state["trial"]
        assert trial["no_expiry"] == bool(arm)
        assert len(records) <= len(trial["records"])
        for old, new in zip(records, trial["records"]):
            for k in ("parent", "birth", "species", "arrival"):
                assert old[k] == new[k]
            assert old.get("residual_tree_origin") == new.get("residual_tree_origin")
            if old["finish"] is None and new["finish"] is not None:
                assert new["finish"][0] > run["start"] + ENDS[i-1]
            if old["finish"] is not None:
                assert old["finish"] == new["finish"] and old["endpoint"] == new["endpoint"]
        if i:
            assert all(r["birth"] > run["start"] + ENDS[i-1]
                       for r in trial["records"][len(records):])
        records = trial["records"]
    limits = json.loads((path / "limits.json").read_text())
    assert len(limits) == len(records)
    owners = {}
    for pos, owner in enumerate(trial["positions"]):
        if owner is not None:
            assert 0 <= owner < len(records)
            owners.setdefault(owner, pos)
    founders = Counter()
    last_birth = {}
    for idx, (record, (mean, limit)) in enumerate(zip(records, limits)):
        parent, species = record["parent"], record["species"]
        assert mean * 6 == TARGET[species] * 5
        cohort, residual = classify_cohort(records, idx, run["start"], len(state["cells"]))
        if cohort == "founders":
            founders[species] += 1
        interval = None
        if parent is not None and species in ("Mite", "Predator"):
            assert records[parent]["species"] == species
            if parent in last_birth:
                interval = record["birth"] - last_birth[parent]
                period = DAY // (8 if species == "Mite" else 4)
                assert interval >= period and interval % period == 0, (path, parent, interval)
            last_birth[parent] = record["birth"]
        if record["finish"] is None:
            end, cause = state["ticks"], "Alive"
            pos = owners[idx]
            cell, temp = state["cells"][pos], state["temperatures"][pos]
        else:
            end, cause = record["finish"]
            pos, cell, temp = record["endpoint"]
            assert not (arm and cause == "Expired")
        assert run["start"] <= record["birth"] <= end <= state["ticks"]
        row = dict(sha=sha, world=path.name, season=SEASONS[season], seed=seed,
                   arm="no-expiry" if arm else "normal", species=species,
                   cohort=cohort,
                   id=idx, parent=parent, birthTick=record["birth"], siblingIntervalTicks=interval,
                   normalLimitTicks=limit,
                   designMeanTicks=mean, endTick=end, observed=end-record["birth"],
                   cause=cause, alive=int(cause == "Alive"), x=pos//26, y=pos%26,
                   role=cell["species"], energy=cell["ra"], water=cell["rb"] & 15,
                   minerals=cell["rb"] >> 4, temperature=temp, ledgerWater=run["ledger"][0],
                   ledgerMinerals=run["ledger"][1], head=previous)
        if residual is not None:
            row.update(residualTreeOwner=residual["owner"], residualTreeSource=residual["source"],
                       residualTreeParentFinishTick=residual["whole_finish"][0])
        yield row
    assert founders == {"Plant": 25, "Mite": 4, "Predator": 1}, founders


def summarize(key, items):
    season, arm, species, cohort = key
    n = len(items)
    alive = sum(i["alive"] for i in items)
    total = sum(i["observed"] for i in items)
    causes = Counter(i["cause"] for i in items)
    gaps = [i["siblingIntervalTicks"] for i in items if i["siblingIntervalTicks"] is not None]
    goal = TARGET[species]
    if cohort == "residual-tree-origin":
        status = "not-founders"
    elif not n or causes["Germinated"]:
        status = "invalid"
    elif arm == "normal":
        status = "control"
    elif total >= n * goal:
        status = "lower-bound-pass" if alive else "pass"
    else:
        status = "pending" if alive else "below-target"
    return dict(season=season, arm=arm, species=species, cohort=cohort, n=n,
                alive=alive, dead=n-alive-causes["Germinated"], total=total,
                days=round(total/n/DAY, 6) if n else None,
                designDays=goal*5/6/DAY, targetDays=goal/DAY,
                assignedDays=sum(i["normalLimitTicks"] for i in items)/n/DAY if n else None,
                ratio=total*6/(n*goal*5) if n else None, status=status,
                intervals=len(gaps), shortestTicks=min(gaps, default=None),
                causes=json.dumps(causes, sort_keys=True))


def write(path, rows):
    with path.open("w", encoding="utf-8", newline="") as handle:
        table = csv.DictWriter(handle, fieldnames=list(rows[0]))
        table.writeheader()
        table.writerows(rows)


def timeline(rows):
    """Count each birth and death on its actual tick, including boundary deaths."""
    for day in DAYS:
        groups = defaultdict(list)
        worlds = defaultdict(lambda: defaultdict(set))
        for row in rows:
            end = (SEASONS.index(row["season"]) * 10 + day) * DAY
            if row["birthTick"] > end:
                continue
            alive = row["alive"] or row["endTick"] > end
            if alive:
                worlds[row["arm"]][row["world"]].add(row["species"])
            item = dict(row, alive=int(alive), observed=min(row["endTick"], end)-row["birthTick"],
                        cause="Alive" if alive else row["cause"])
            for label in ("all", row["season"]):
                groups[label, row["arm"], row["species"], row["cohort"]].append(item)
        for arm in ("normal", "no-expiry"):
            present = list(worlds[arm].values())
            animals = {"Mite", "Predator"}
            print("BASIN_CENSUS", day, arm, "animals", sum(animals <= p for p in present),
                  "with_grass", sum(animals | {"Plant"} <= p for p in present))
            for species, count in (("Mite", 80), ("Predator", 20), ("Plant", 500)):
                assert len(groups["all", arm, species, "founders"]) == count
                groups["all", arm, species, "offspring"]
        for key, items in sorted(groups.items()):
            result = dict(day=day, **summarize(key, items))
            if key[0] == "all" and key[2] in ("Mite", "Predator", "Plant"):
                print("LIFE_DAY", json.dumps(result, separators=(",", ":")))
            yield result


def main():
    root = Path(os.environ["LIFE_DIR"])
    sha = os.environ["GITHUB_SHA"]
    rows, groups = [], defaultdict(list)
    for season, seeds in enumerate(SEEDS):
        for seed in seeds:
            for arm in (0, 1):
                for row in read_chain(root, sha, season, seed, arm):
                    rows.append(row)
                    for label in (row["season"], "all", f"seed-{seed}"):
                        groups[label, row["arm"], row["species"], row["cohort"]].append(row)
                for species in ("Mite", "Predator"):
                    for label in (SEASONS[season], "all", f"seed-{seed}"):
                        groups[label, "no-expiry" if arm else "normal", species, "offspring"]
    # Preserve the pre-existing CSV shape when no such actual event exists.
    if any("residualTreeOwner" in row for row in rows):
        for row in rows:
            for field in ("residualTreeOwner", "residualTreeSource", "residualTreeParentFinishTick"):
                row.setdefault(field, None)
    write(root / "individuals.csv", rows)
    history = list(timeline(rows))
    write(root / "timeline.csv", history)
    summary = [summarize(key, items) for key, items in sorted(groups.items())]
    write(root / "cohorts.csv", summary)
    # Validate the last reconstructed snapshot against the final report.
    by_key = {(r["season"], r["arm"], r["species"], r["cohort"]): r
              for r in history if r["day"] == DAYS[-1]}
    for key, items in groups.items():
        if not key[0].startswith("seed-") and items:
            assert by_key[key] == dict(day=DAYS[-1], **summarize(key, items))
    for row in summary:
        if row["season"] == "all" and row["cohort"] == "arrivals":
            print("LIFE_ARRIVAL", json.dumps(row, separators=(",", ":")))
        if (row["season"] in SEASONS + ["all"] and row["arm"] == "no-expiry" and
                row["species"] in ("Mite", "Predator") and row["cohort"] == "founders"):
            print("LIFE_SEASON", json.dumps(row, separators=(",", ":")))
    print("LIFE_REPORT", len(rows), "individuals", len(summary), "groups")


if __name__ == "__main__":
    main()
