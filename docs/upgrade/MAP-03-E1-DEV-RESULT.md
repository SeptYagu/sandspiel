# MAP-03 E1 ordinary receiving edges: negative development gate; stop

Design frozen in [pre-registration](MAP-03-E1-PREREG.md), commit `965561124765890b81e2027d81423287b902b05d`, before test implementation. Tested base `f37829912585c0b737ce0f62fd0c9e63bdd4b584`, candidate `e1e3af6694db0374fb0c9a4304708394079817ae`, [Actions 50466296394](https://github.com/SeptYagu/sandspiel/actions/runs/50466296394), job 155717100664. CI completed successfully; the design gate is **not met**. [Artifact map03-e1-geometry](https://github.com/SeptYagu/sandspiel/actions/runs/50466296394/artifacts/17301276053) 2397 archive bytes, SHA-256 `9b5a26a3536c00827b305d0eb1a91b98615eca0c7b963d473a24bafe0252a8c2`; geometry.json includes every soil swap coordinate. The following reference numbers remain reproducible after archive expiry.

|Terrain|Size|Founders|Qualified sides, old→new|New sides / distinct gaining founders|Lost sides|Soil cells relocated|Geometry threshold|
|---|---:|---:|---:|---:|---:|---:|---|
|grassland|300|19|19 → 20|1 / 1|0|8|fail|
|grassland|450|43|39 → 40|1 / 1|0|5|fail|
|wetland|300|12|4 → 4|0 / 0|0|0|fail|
|wetland|450|32|24 → 26|2 / 2|0|13|pass|
|mountain|300|21|11 → 12|1 / 1|0|7|fail|
|mountain|450|26|14 → 14|0 / 0|0|0|fail|
|desert|300|0|0 → 0|0 / 0|0|0|unchanged control|
|desert|450|0|0 → 0|0 / 0|0|0|unchanged control|

Six inhabited maps: only wetland 450 provided new qualifying sides for two distinct founders. Overall qualified side count rose 111→116, with five new sides total and 33 original soil cells moved. No formerly qualified side disappeared. Both deserts reproduced identical cell arrays. Exact cell state multisets (4 bytes per cell), all seed cells, supporting columns, water columns, non-soil solids, simulated temperature field, mineral/water inventory and simulation seed were retained; repeated E1 overlay was deterministic. Runtime and v1 generator files were unchanged. Raw ledger and hashes for each map follow.

First refusal reason in the deterministic order, not independent causes: source occupied, liquid, boundary or used: 67; source height or mineral: 75; insufficient legal deposits: 30; new receiving grade: 17; new side absent or lost side: 1. Source height/mineral is a joint check, so no conclusion about a mineral deficiency. Hard constraints yielded few nearby legal relocations; ordinary final geometry alone does not establish a cause of F1 losses.

**Decision:** do not widen the design, switch boards, tune germination, run the paired native trajectories, use the reserve holdout or deploy E1. No new germination, retained rooted daughters, maternal survival or consumer outcomes were measured. The prior original engine trace remains separate: 775 daughters, 173 ever seen on soil/organic, 92 ever actually eligible, 91 sprouts, 18 continuously rooted for ≥9600 ticks. These are not E1 outcomes or device acceptance.

<details><summary>Raw board hashes, paired ledgers, and per-case first-refusal counts</summary>

```json
[
  {
    "env": "grassland",
    "n": 300,
    "seed": "ordinary-buffer-0804/grassland/300",
    "pass": false,
    "founderCount": 19,
    "qualifiedBefore": 19,
    "qualifiedAfter": 20,
    "addedSides": 1,
    "gainingFounders": 1,
    "lostSides": 0,
    "movedCells": 8,
    "refusals": {
      "source occupied, liquid, boundary or used": 5,
      "source height or mineral": 11,
      "insufficient legal deposits": 2
    },
    "baseline": "6e3b51f2bfbf43950b7ef4365ee1313995fe2f18ac522932ae4d2d0525f5eb5b",
    "candidate": "583a8735e1f0f39b63dbba0cea563740b5cc6673afdf4d395df100fb03928aeb",
    "heat": "e4f41df8b5333571a1bb216f760c3bfd4907a677b8723d821cf980064d7754e0",
    "simulationSeed": 3668985054,
    "budgets": {
      "liquid": 406,
      "soilWater": 41444,
      "minerals": 56940,
      "seeds": 19
    }
  },
  {
    "env": "grassland",
    "n": 450,
    "seed": "ordinary-buffer-0804/grassland/450",
    "pass": false,
    "founderCount": 43,
    "qualifiedBefore": 39,
    "qualifiedAfter": 40,
    "addedSides": 1,
    "gainingFounders": 1,
    "lostSides": 0,
    "movedCells": 5,
    "refusals": {
      "source occupied, liquid, boundary or used": 21,
      "new receiving grade": 7,
      "insufficient legal deposits": 7,
      "source height or mineral": 11
    },
    "baseline": "92559219d4c3b3f82e4aaf35ffa041d8dd6cb21f716a070c60520ee037d694ac",
    "candidate": "052d18cd84adb0d117e3a2b8aa6668c35ac50b855e529edab234afd460ae9649",
    "heat": "50b72d84faab86c890cc7b343c5da1addab2c1447c2ae1ee6194aa674779b9db",
    "simulationSeed": 4165403102,
    "budgets": {
      "liquid": 922,
      "soilWater": 102826,
      "minerals": 141495,
      "seeds": 43
    }
  },
  {
    "env": "wetland",
    "n": 300,
    "seed": "ordinary-buffer-0804/wetland/300",
    "pass": false,
    "founderCount": 12,
    "qualifiedBefore": 4,
    "qualifiedAfter": 4,
    "addedSides": 0,
    "gainingFounders": 0,
    "lostSides": 0,
    "movedCells": 0,
    "refusals": {
      "source occupied, liquid, boundary or used": 11,
      "insufficient legal deposits": 6,
      "source height or mineral": 2,
      "new receiving grade": 1
    },
    "baseline": "8d2d0c3ddc25897ab599c7a1f0b9b58a4b6537d949b7bba40637ff2cbb257080",
    "candidate": "8d2d0c3ddc25897ab599c7a1f0b9b58a4b6537d949b7bba40637ff2cbb257080",
    "heat": "126ded4d2f9d4f882473991dde28f47b65e6cdbfe3ec4422a390567398c12061",
    "simulationSeed": 1107998168,
    "budgets": {
      "liquid": 1502,
      "soilWater": 77126,
      "minerals": 80652,
      "seeds": 12
    }
  },
  {
    "env": "wetland",
    "n": 450,
    "seed": "ordinary-buffer-0804/wetland/450",
    "pass": true,
    "founderCount": 32,
    "qualifiedBefore": 24,
    "qualifiedAfter": 26,
    "addedSides": 2,
    "gainingFounders": 2,
    "lostSides": 0,
    "movedCells": 13,
    "refusals": {
      "source occupied, liquid, boundary or used": 18,
      "insufficient legal deposits": 8,
      "source height or mineral": 7,
      "new receiving grade": 5
    },
    "baseline": "86448eb220daed8c25f15f6514266629a18b61b6da62fe44a40f64fca54fd00f",
    "candidate": "486f634ef3da0fa3d0e84cb79d25897132b4c76e58f00f6c3501840b27c31c0e",
    "heat": "871a284974045917c19700acc733424d13a1af6dd5f2294ddd1ba23d44895dd1",
    "simulationSeed": 3813675452,
    "budgets": {
      "liquid": 1988,
      "soilWater": 168117,
      "minerals": 179304,
      "seeds": 32
    }
  },
  {
    "env": "mountain",
    "n": 300,
    "seed": "ordinary-buffer-0804/mountain/300",
    "pass": false,
    "founderCount": 21,
    "qualifiedBefore": 11,
    "qualifiedAfter": 12,
    "addedSides": 1,
    "gainingFounders": 1,
    "lostSides": 0,
    "movedCells": 7,
    "refusals": {
      "source occupied, liquid, boundary or used": 5,
      "insufficient legal deposits": 3,
      "source height or mineral": 19,
      "new receiving grade": 3
    },
    "baseline": "bf13f97dc6ce681911c338bb3fb9e991bb3d63e9420d15db1eceedbd9cca5ff1",
    "candidate": "291b726b5c46d9667e63e6a00459df9c92c3e172d818657eb0bcfbef0b1569cc",
    "heat": "4610426721bdad6adefd11e53070857d2d7d98833089dcd8c59d664116ab9fea",
    "simulationSeed": 1225591814,
    "budgets": {
      "liquid": 39,
      "soilWater": 13200,
      "minerals": 15876,
      "seeds": 21
    }
  },
  {
    "env": "mountain",
    "n": 450,
    "seed": "ordinary-buffer-0804/mountain/450",
    "pass": false,
    "founderCount": 26,
    "qualifiedBefore": 14,
    "qualifiedAfter": 14,
    "addedSides": 0,
    "gainingFounders": 0,
    "lostSides": 0,
    "movedCells": 0,
    "refusals": {
      "source height or mineral": 25,
      "source occupied, liquid, boundary or used": 7,
      "insufficient legal deposits": 4,
      "new side absent or lost side": 1,
      "new receiving grade": 1
    },
    "baseline": "3fe9b458c06c8b0c416a1157da7e3809659a190fb18d961d7fb25ef9b44efc99",
    "candidate": "3fe9b458c06c8b0c416a1157da7e3809659a190fb18d961d7fb25ef9b44efc99",
    "heat": "2a018f342eda6388d7c383d3afc08b9a286570e5c887f4985b39d5fead5f47c1",
    "simulationSeed": 1722009862,
    "budgets": {
      "liquid": 156,
      "soilWater": 28843,
      "minerals": 33954,
      "seeds": 26
    }
  },
  {
    "env": "desert",
    "n": 300,
    "seed": "ordinary-buffer-0804/desert/300",
    "pass": true,
    "founderCount": 0,
    "qualifiedBefore": 0,
    "qualifiedAfter": 0,
    "addedSides": 0,
    "gainingFounders": 0,
    "lostSides": 0,
    "movedCells": 0,
    "refusals": {},
    "baseline": "42128c87f320c919bbdc09654a5d03928b9c5d6725b23d9de3fc29015ffe947b",
    "candidate": "42128c87f320c919bbdc09654a5d03928b9c5d6725b23d9de3fc29015ffe947b",
    "heat": "7e53329f831ba71fd894eed2f7f8b867dd14dc0f4187ceb9d7ee6256c6dd1996",
    "simulationSeed": 2029639696,
    "budgets": {
      "liquid": 0,
      "soilWater": 0,
      "minerals": 3900,
      "seeds": 0
    }
  },
  {
    "env": "desert",
    "n": 450,
    "seed": "ordinary-buffer-0804/desert/450",
    "pass": true,
    "founderCount": 0,
    "qualifiedBefore": 0,
    "qualifiedAfter": 0,
    "addedSides": 0,
    "gainingFounders": 0,
    "lostSides": 0,
    "movedCells": 0,
    "refusals": {},
    "baseline": "f4923da0d7629dfab31fa6bdffe437724956412000c88ab22dc9ac3eb3cbfd49",
    "candidate": "f4923da0d7629dfab31fa6bdffe437724956412000c88ab22dc9ac3eb3cbfd49",
    "heat": "ca2d33eea13ae4e942c7847bd39573af67abfecb11439d340d754beeff2b4e72",
    "simulationSeed": 1089482836,
    "budgets": {
      "liquid": 0,
      "soilWater": 0,
      "minerals": 8596,
      "seeds": 0
    }
  }
]
```
</details>
