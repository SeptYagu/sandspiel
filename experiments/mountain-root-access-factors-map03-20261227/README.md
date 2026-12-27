# MAP-03 independent equal-stock woody-root access factor and actual contact limitation

Detached research evidence only, with the single parent `1fb01e210eb41fa3c3d8f1dee25fc732efc2c819` from the previous independent mountain grove study. It neither alters the preceding experiment, default game engine, user save/gameplay, production branch, CI workflow, or online release. No earlier R393–395 data was used. No new Actions, compiler/Rust build, browser or device qualification. No LIFE-120, tenfold maternal reproduction, woody individual survival, completed MAP-03/MAP-04 or long-term ecosystem claim.

## Independent intervention

Previous mountain grove work found genuine seed productivity improvement in the single-tree factor but mixed woody tissue/grass D4 decline. This new trial measures whether shifting finite existing water and nutrients into nearby tree root access zones can separate a short benefit from later starvation. Production source at `b72407973f07b6cbf9f27c7c98d2657ae0729b01` (v330). Use exact already released 208104-byte WASM SHA256 `87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d`, Git blob `89c4c5bcc1b9f747bb4c7332e4bb537816e070f1`. Source `crate/src/woodland.rs` at that pin provides actual four-neighbor soil uptake, so availability is explicitly measured on real Soil neighbors; no attempt to modify uptake or growth thresholds was made here.

- Four newly fixed independent maps, `map03-root-buffer-01` and `map03-root-buffer-02` at 300/450, not the earlier 48/32 worlds. All four started from genuine prior tree-only opening logic, with 4 distinct placed tree seeds at eligible physical soil pockets. The new factor changes **only existing Soil W/N bytes at tick zero**; it does not add trees, grass seeds, liquid or minerals, change terrain, or inject any resources during evolution. Every planted tree seed and grass seed is initial stock, never a natural birth.
- Each selected tree site paid exactly8 real W/8 real N from its existing deep soil while preserving at least1 remaining unit at every paid source. Total32W/32N per map, with the same exact disbursement receipts for all four new resource factor arms. Near targets are actual eligible Soil within Manhattan radius3 of a natural root start, away from ordinary grass support and original water. Remote control uses actual existing seedless distant soil, the same transfers, and normal soil capacity. Root-near W targets ceiling5, N ceiling7; pay to eligible cells one unit per pass before a second unit. The remote control is not zero treatment and its ecological results must be retained separately from the unchanged prior tree-only baseline.
- Five arms: `stock` unchanged prior tree-only opening; `all-remote` both paid W/N deposited far; `W-local` W near roots and N far; `N-local` N near roots and W far; `WN-local` both near roots. Every original seed record and original pond column is preserved. Exact total opening modeled W/N/grass seeds/tree seeds respectively: 300-01 [14098,17036,17,4], 300-02 [12766,15389,17,4], 450-01 [31850,38262,27,4], 450-02 [28876,34632,24,4]. Each map/arm has paid physical resource receipts and per-arm opening state digest. Repeated identical common opening receipts are encoded once per map **after** exact equality comparison; all actual observations, per-arm hashes and times are retained.
- 20 real separate engines ran with five parallel worker subprocesses. Ten `-02` cases ran to elapsed9,600 ticks / D1; ten `-01` cases ran to38,400 ticks / D4 and also sampled at D1. Samples at 0,256,2048,9600 and for D4 cases 38400; no selected-good-map replacement. Every world checkpoint's physical W/N compartment sum equals initial actual census totals. Root/stem/leaf cell scan counts equal native ecology census. Measurements are actual published engine operations, not synthetic physics. Each world records actual wall time, user/system CPU time, maxRSS and state digest; cumulative per-world walls1155.683s, CPU user1166.700s/system2.317s, observed maximum process RSS90712KiB, not total concurrent memory. No terminal time is treated as device simulation speed.

## Actual persistent soil-contact bottleneck

These are **instantaneous counts of current live TreeRoot cells**. They are not numbers of individually tracked organisms, nor an inference that an initial planted tree has survived. A root has a physical soil neighbor when at least one of its actual four adjacent cells is Soil. "Soil-present all dry" counts roots with present soil neighbors yet none of those actual soil cells has W>0; "soil-present all N0" is the corresponding fertility inventory. Roots with no Soil neighbor are not included in either measure. Physical woody connectivity uses actual four-connected tissue cells and flags components having a TreeRoot next to Soil or Organic, not individual survival or an artificial root benefit. No mother IDs available from this engine.

Across all 20 actual D1 worlds, **105/105** counted roots still have actual Soil neighbors, and **105/105** have no wet Soil neighbor. 99/105 root cells themselves have W0; 99/105 roots with Soil contacts have only N0 neighbors. Across all 10 actual D4 worlds, **34/34** counted TreeRoot cells still have actual Soil neighbors, and **34/34** have neither wet nor N-positive Soil neighbors. 31/34 roots themselves are W0. These directly measured depleted-contact observations separate this real limitation from the alternative explanation that roots simply do not contact Soil. They do not by themselves establish why water or minerals became unavailable (uptake, movement and resource competition remain possible), or prove the optimum numerical thresholds in the engine.

At tick256 near W briefly decreases inner root W0 from 11/16 (equal-stock remote) to7/16, but by tick2048 is14/16 vs remote13/15, and at D1 no wet actual Soil neighbor remains for any of those roots. Finite early resource addition alone plainly did not persist to D4.

## Ecological effects retained without default activation

Native grass germinations and committed grass seed births do not include opening seed counts. Woody is summed live root/stem/leaf cell occupancy, not individual survival or naturally born tree seeds. Roots with no Soil contact are zero in these D1/D4 rows, so the soil-present depletion numerators are not combined with absent-contact cases.

| Elapsed | Arm | Worlds | Genuine grass germinations | Genuine grass births | Grass cells | Woody cells | Mites | Fungi | Root internal W0 | Soil neighbors all dry | Soil neighbors all N0 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| D1 | stock | 4 | 212 | 108 | 1552 | 127 | 9 | 10 | 17/18 | 18/18 | 18/18 |
| D1 | all-remote | 4 | 200 | 91 | 1357 | 117 | 15 | 0 | 15/17 | 17/17 | 17/17 |
| D1 | W-local | 4 | 217 | 102 | 1681 | 162 | 14 | 24 | 18/19 | 19/19 | 17/19 |
| D1 | N-local | 4 | 197 | 98 | 1535 | 169 | 11 | 3 | 25/27 | 27/27 | 24/27 |
| D1 | WN-local | 4 | 197 | 93 | 1324 | 197 | 8 | 0 | 24/24 | 24/24 | 23/24 |
| D4 | stock | 2 | 229 | 341 | 1373 | 49 | 89 | 22 | 10/11 | 11/11 | 11/11 |
| D4 | all-remote | 2 | 246 | 292 | 1180 | 32 | 138 | 42 | 6/6 | 6/6 | 6/6 |
| D4 | W-local | 2 | 231 | 269 | 1242 | 22 | 71 | 18 | 6/7 | 7/7 | 7/7 |
| D4 | N-local | 2 | 209 | 270 | 1156 | 26 | 106 | 24 | 7/7 | 7/7 | 7/7 |
| D4 | WN-local | 2 | 216 | 236 | 974 | 18 | 104 | 16 | 2/3 | 3/3 | 3/3 |

The **separable positive result** is near-W D1 versus matched paid remote: genuine grass births91→102 (+12.1%), standing grass1357→1681 (+23.9%), live woody tissue117→162 (+38.5%). On the independent -02 pair this true birth benefit occurred in both maps (30025→31,45027→32). The separate unchanged stock baseline has108 D1 true births, so the near-W candidate is still below stock in that metric, despite grass1552→1681 and woody127→162. Other placement factors are mixed. The absolute no-new-redistribution case and all paid controls remain part of the evidence.

The **longer-run negative result** must not be discarded: D4 near-W true births292→269 (remote control), living grass1180→1242, woody32→22. Relative to unchanged stock, D4 true births341→269, grass1373→1242, woody49→22. Individually 300 D4 near-W true births113 vs stock106 and remote139; 450156 vs remote153 and stock235. D4 mites89 in stock,138 remote,71 near-W. Near-N and both-local also fail to repair the universal measured dry/depleted contact state. Thus preserve early resource-access yield and direct bottleneck, not "promote" any tested placement as a universal opening/default or claim a lasting native fix.

## Reproduction and retained files

Node v24.24.0; give the already released exact WASM file as `SAND_V330_WASM`. The standalone script verifies its digest, uses the real unchanged WASM ABI, constructs each deterministic fresh map and factor, and never alters game source or deployment. Run any of the five arm names from above using the fixed dimensions and seed names. The script accepts `--plan` after a valid arm to return only the actual finite opening receipts and digest. Raw actual cases are split by the two **distinct** prospective map seeds (D1 phase -02 and D4 phase -01), without duplicating completed worlds.

```sh
SAND_V330_WASM=/authorized/local/released.module.wasm node sand-map03-root-access-factors-20261227.cjs 300 map03-root-buffer-02 W-local
SAND_V330_WASM=/authorized/local/released.module.wasm node sand-map03-root-access-factors-20261227.cjs 450 map03-root-buffer-01 all-remote
```

The D1 JSON retains 10 actual D1-only worlds, matching common physical plan receipts and complete per-arm observations. The D4 JSON retains ten actual extended worlds, all actual daily/contact counts, complete finite resource receipts, and derived cross-phase summaries/CPU logs (not additional worlds). Both files were separately read back by an independent Python check before archive, checking 20 distinct worlds, exact prescribed checkpoint sets, actual initial stock equality, actual contact population equals native tree census, and aggregate contact figures. The manifest identifies exact source and files. No formal build/device acceptance, publishing or branch advance is implied.
