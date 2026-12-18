# MAP‑01 / first optional wet-bank meadow: preregistration, not acceptance

Candidate scope: one opt-in recipe, `version:2 / environment:grassland / variant:wet-bank-meadow`. Leaving the selector alone still makes a blank world; choosing classic Grassland still invokes the immutable v1 kernel. The 300 and 450 boards have one shallow enclosed pond with two gradual wet banks, finite moisture/fertility, organic litter, grass seeds and up to one tree seed/fungus on each shore. No initial predators, extra water source, simulation hooks or change to a saved world. The fixed Riverbend monitoring world is unrelated.

- Text seeds per size: `rw2-baseline-01..16` development, `rw2-holdout-01..08` untouched by tuning. Geometry signature before inspecting trials: one level bounded pond, wet span 15–29% of width, consecutive surface heights differ by at most one cell. Habitat signature: both dry banks have ≥4% of world width in supported moist, nutrient-bearing surface columns within the nearest 6% of width, each with at least two grass seeds and optional litter. At least one seeded substrate on each bank must actually touch liquid horizontally. Count water touching the bed versus the seed itself separately; do not infer one from the other. Name, palette and total seed count are not acceptance.
- Three paired arms: (A) unmodified classic grassland, (B) exactly its seed particles redistributed toward the same banks, with identical terrain, temperatures, water, mineral and seed budgets, (C) candidate terrain, planting and resource distribution. B isolates placement in v1. Difference C–B does not identify any single changed factor. Report all zeros/failures. Producer benefits must be repeatable on both resolutions and on held-out worlds; no planet-wide claims from one seed.
- All three share the same map text, evolution seed, starting spring phase, ordinary age/death mode, native current shared-bed behavior, and calm boundary. Run actual `Universe::tick()` 38,400 and 115,200 times. Count plant identities registered by real grass-seed germinations by day 4 (including those subsequently lost); count those **same** plant identities still alive on day 12; report seed ancestry, food counts, water and minerals separately. No unrelated replacements. This is a game ecological experiment, not true GPU/device throughput or LIFE-120 proof.
- First no-deploy Actions builds and exercises the optional UI/save path, verifies all 48 structural maps (all 192 v1 golden boards still replay) and times only development seed 01, six native runs, hard 25-minute job cap. Use that observed cost before allocating the other seeds; do not claim the pilot is the entire panel, do not swap a failed seed for a different one. No performance or ecology result yet.

## First pilot evidence, not release

[Read-only preview #50391508018](https://github.com/SeptYagu/sandspiel/actions/runs/50391508018), code `0baa91bc439391534e2d1d692b4d9b6154523621`, passed seven jobs. Both shores had real liquid horizontally touching supporting beds with actual grass seeds on 24/24 maps at both sizes (classic 0/24 and 2/24). In the development seed 01 native pilot, day-4 true germinations / those same plant IDs alive at day 12: classic 36/5, placement 21/0, meadow 37/6 at 300; classic 50/6, placement 30/0, meadow 58/14 at 450. The matched comparison identified useful substrate distribution, not broad confirmation. Initial old meadow water was ~30% below classic and minerals ~46% below, contrary to overall richness. No deployment and no expansion to 138 untested board trials for this candidate.

## Funded-uplands refinement: development phase, before unblinding v2 holdouts

Keep the preceding meadow as the lean control, preserve pond/ground heights, free water, heat and each species' exact initial positions/bytes. No new plants or hidden supply. The enriched arm invests finite water and fertility in upland topsoil and two separated wet litter patches, retains a drier crest and the original productive banks. Soil holds at most six water units per cell; litter holds its real packed water and nutrients. Compare classic/lean/enriched or use the existing placement-only control to distinguish geometry, positioning and resource budget. Quantify true surface stock separately from deep reserves: only thawed, supported, non-submerged direct soil/litter with air or grass seed above; additionally sum water and nutrition directly under actual grass seeds. State explicitly these are available on contact, not already consumed. Check existing water/mineral totals and retain all failures.

Freeze 16 development structural seeds per resolution; do not inspect new-arm holdouts during this refinement. Gate each size/seed on finite whole-world water/minerals and accessible surface-stock water/minerals no lower than classic; preserve the existing geometry/seeded-bank tests. Report how many sides have an upland grass seed actually touching the new rich litter. Ecology pilot: preselect development seed 01 (new arm only, reuse exact unchanged controls) and seed 07 (classic, lean and rich, same evolution seed), both sizes; 8 native jobs maximum. Same true day4/day12 identity endpoints. Further holdouts or deployment require separate review.

## Frozen paired panel: acceptance exercise, not a release

Before unblinding the enriched arm, the terrain, engine and optional browser recipe
are fixed at `d3759efe90950edb49bc619f52479d7be3788121` (the only follow-up files are
test/analysis and this preregistration). Compare unchanged classic and frozen
enriched meadow at 300 and 450: 16 development plus 8 held-out seeds in each size,
96 complete 12-day boards, no configuration changes, replacements or exclusions.
Only development pairs 01 and 07 were used to choose between the lean and funded
variants. The previously checked *lean* structure is not counted as an enriched
holdout. No panel result is used to select new parameters in this experiment.
Run 12 four-pair shards; alternately test classic/rich or rich/classic under the
same CI runner. A native failure is reported under its actual seed; no run goes
live. Include a fresh duplicate map-generation scan and isolated Chromium state
round trips with the exact branch.

Archive raw tick 0/9,600/38,400/115,200, per-board CSV, and separate 300/450
development/holdout means or medians, paired change direction and worst declines.
Report genuinely germinated IDs through day 4 and those same shoots alive at day
12, separately reporting shoots from tick-zero seeds and their retention per
starting seed. Expect a positive median paired day-12 retention delta and a
majority of improving held-out maps at each size for a positive producer claim.
Report day-4 decline, limited founder success, or regressions honestly even if
total grass rises. Compare fungal presence, initially placed fungi actually alive
at days 1/4/12, additional arrivals and natural reproduction (initial placement
never counts). Also report mites, predators, established trees and their relevant
births. This is not a requirement that every board contain enemies. A repeatable
fungal or other ecology loss is a disclosed review item, not hidden by grass
gains. Evaluate native time with same-runner pairs but do not imply 5×/10×
acceptance, GPU state, sustained UZ801 rate, LIFE-120 or a production deployment.

## 完整配对验收（2026-12-18）

[隔离 Actions 50393453054](https://github.com/SeptYagu/sandspiel/actions/runs/50393453054) 的测试 SHA 为 `21f6db43db73c650ef1d92df1b0a4fb882cbbfaa`，冻结玩家代码来自 `d3759efe90950edb49bc619f52479d7be3788121`。14/14 jobs 通过，[原始逐世界数据及汇总](https://github.com/SeptYagu/sandspiel/actions/runs/50393453054/artifacts/17271255063)、[生成和浏览器证据](https://github.com/SeptYagu/sandspiel/actions/runs/50393453054/artifacts/17269549065)。报告可用相同 SHA 的日志及 CSV/JSON 核查。测试不发布、不改固定 Riverbend 试验场。

48 组成对（96 张图，每图 115,200 tick，正常到龄死亡），每个尺寸 16 个开发种子、8 个未用来调整这份配方的留出种子。热场与播种流由生成器产生，后续演化随机种子在同对内相同。相对原草地：

| 地图 / 组别 | 第 4 日前实际发芽 | 这批幼苗第 12 日还活着 | 第 12 日幼苗增加 / 持平 / 减少 | 仅初始投放草籽的同批幼苗第 12 日还活着 |
|---|---:|---:|---:|---:|
| 300 开发 16 对 | 674 → 810 | 86 → 323 | 15 / 0 / 1 | 82 → 260 |
| 300 留出 8 对 | 345 → 451 | 28 → 168 | 8 / 0 / 0 | 24 → 135 |
| 450 开发 16 对 | 877 → 1,194 | 170 → 480 | 15 / 1 / 0 | 165 → 380 |
| 450 留出 8 对 | 448 → 589 | 78 → 219 | 8 / 0 / 0 | 72 → 161 |

死亡的早期幼苗仍计入发芽，不拿第 4 日之后出现的新植株替代同一 ID。按起始草籽数归一，留出组各配对存留率差的中位数为 +36.85 / +19.94 个百分点。48/48 张新图两岸各有被水实际横向接触的播种土床、两处另分开的上坡播种枯落斑；旧草地分别是 0/24、2/24 张拥有两岸播种触水床。留出组接触得到的表层水较旧草地增加 35–118% / 36–119%，有效表层矿物增加 22–96% / 22–97%；所有成对地图的总水、总矿物在检查点守恒。浏览器实测精确候选在英文桌面、中文竖屏、英文横屏的创建、备份导出/导入/刷新，保留原 seed、配方、手工编辑、温度和 tick；192 张 v1 基准图仍逐字节一致。以上不是实体触屏或 GPU 吞吐结果。

**明确得失**：300/450 第 12 日螨虫共 293 → 1,469／968 → 2,585 格，独立存活树株 0 → 14／9 → 33；捕食者 1 → 19／11 → 35 格，仍有无捕食者或减少的个别对照。真菌不算通过长期改善：两尺寸第 12 日有菌世界 21/48 → 17/48，尽管活体格总数 74 → 127、真正繁殖事件 8 → 23。300 留出组由 2/8 → 0/8（5 → 0 格）；450 为 3/8 → 4/8（14 → 18 格）。初始放入的 96 个菌落有 89 个在第 1 日可追踪，30 个到达约 3.5 日（常规到龄范围）；无第 4/12 日初始菌落不可以说是提前死亡或已具备持续补充。下一次只另试相连的有限湿枯落斑及真菌实际扩散范围；预先登记不同留出种子，比较第 4/12 日菌落与同批幼苗的保留，别调整现有物种或启动后台补种来充数。

**成本及真机复验（未做）**：同 runner 交替比较的原生总耗时中位比，300 开发/留出为 1.065×/1.078×，450 为 1.066×/1.047×；属于更活跃盘面的测试负载，不推导真机帧率或可稳定倍速。Node 同次创建的 P50/P95：300 旧 0.80/10.85 ms，新 1.46/17.74 ms；450 旧 1.75/3.49 ms，新 2.93/5.14 ms。返回的 typed buffers 同为 540,900/1,216,350 字节，不是进程峰值。正式复验先用同一个已通过 Actions 的构建、同一实体 Windows Edge 的硬件 WebGL（记录 GTX 1070 Ti/UHD 630 后端，不使用 SwiftShader）；用独立浏览器档位新建 300/450 Classic 和 Meadow，相同文字种子，等模拟 tick 的 d4/d12 活草/螨虫场景开始，用 `?profile=60` 交替 1×/5×，记录每对输入、画面提交间隔和有效步率。450 代表性的活跃场景用 `?profile=900` 交替 10×；有风补一组，保留整段与每分钟 tick/s、窗口焦点、活体计数、掉帧和 GPU 状态。当场景失去代表性或实际设备不可用，标未完成，不将云端数字冒充 600 步/秒结论。不要调整小棒 15 步/秒常驻进程的限额、固定场景或真实用户存档。

这支持先推进**可选草甸的生产者开局**，不能勾掉 MAP-04、真菌持久性、5×/10× 或 LIFE-120；正式 SHA、`uz801-dist` 和公网构建标记尚待核验。
