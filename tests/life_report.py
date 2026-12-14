"""Recheck segment chains before publishing the reference-basin diagnostics."""
from collections import Counter, defaultdict
import csv
import hashlib
import json
import os
from pathlib import Path

DAY = 9600
SEEDS = [[16, 73, 191, 1, 2], [3, 4, 5, 6, 7], [8, 9, 10, 11, 12], [13, 14, 15, 17, 18]]
SEASONS = ["spring", "summer", "autumn", "winter"]
TARGET = {"Mite": 79920, "Predator": 160560, "Plant": 390960, "Seed": 1036080,
          "TreeSeed": 2303280, "Fungus": 39600, "TreeStem": 5068080}


def read_chain(root, sha, season, seed, arm):
    path = root / f"{season}-{seed}-{arm}"
    run = None
    records = []
    for i, elapsed in enumerate((137, DAY + 137, 10 * DAY)):
        data = (path / f"{i}.json").read_bytes()
        part = json.loads(data)
        if run is None:
            run = part["run"]
            assert run["sha"] == sha and run["rules"] == "basin-v3"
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
            for k in ("parent", "birth", "species"):
                assert old[k] == new[k]
            if old["finish"] is not None:
                assert old["finish"] == new["finish"] and old["endpoint"] == new["endpoint"]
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
        if parent is None:
            founders[species] += 1
            assert record["birth"] == run["start"]
        else:
            assert 0 <= parent < idx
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
        yield dict(sha=sha, world=path.name, season=SEASONS[season], seed=seed,
                   arm="no-expiry" if arm else "normal", species=species,
                   cohort="founders" if parent is None else "offspring",
                   id=idx, parent=parent, birthTick=record["birth"], siblingIntervalTicks=interval,
                   normalLimitTicks=limit,
                   designMeanTicks=mean, endTick=end, observed=end-record["birth"],
                   cause=cause, alive=int(cause == "Alive"), x=pos//26, y=pos%26,
                   role=cell["species"], energy=cell["ra"], water=cell["rb"] & 15,
                   minerals=cell["rb"] >> 4, temperature=temp, ledgerWater=run["ledger"][0],
                   ledgerMinerals=run["ledger"][1], head=previous)
    assert founders == {"Plant": 25, "Mite": 4, "Predator": 1}, founders


def summarize(key, items):
    season, arm, species, cohort = key
    n = len(items)
    alive = sum(i["alive"] for i in items)
    total = sum(i["observed"] for i in items)
    causes = Counter(i["cause"] for i in items)
    gaps = [i["siblingIntervalTicks"] for i in items if i["siblingIntervalTicks"] is not None]
    goal = TARGET[species]
    if not n or causes["Germinated"]:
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
    write(root / "individuals.csv", rows)
    summary = [summarize(key, items) for key, items in sorted(groups.items())]
    write(root / "cohorts.csv", summary)
    for row in summary:
        if (row["season"] in SEASONS + ["all"] and row["arm"] == "no-expiry" and
                row["species"] in ("Mite", "Predator") and row["cohort"] == "founders"):
            print("LIFE_SEASON", json.dumps(row, separators=(",", ":")))
    print("LIFE_REPORT", len(rows), "individuals", len(summary), "groups")


if __name__ == "__main__":
    main()
