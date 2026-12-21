# OBS-01 / ECO-00E · daily actual grass germination (isolated preview acceptance)

After MAP-02's registered shelf was rejected, do not tune those trials to force a pass. The active [requirements](../REQUIREMENTS.md) and [upgrade plan](../UPGRADE-PLAN.md) call for real ecological-flow observations beyond standing plant/seed inventories, while MAP-03 depends on further checked terrain and true hardware throughput/lifespan remains separately gated. First off-device portion: count only committed grass Seed-to-Plant transitions; show ordinary germination and successful physically emerged shared-bed germination separately. A brush placing a plant/seed, parked but un-emerged seed, movement, branch, tree/fungus, canceled step or same shoot counted twice must contribute zero. Deposit exactly one event at the actual native success path; add no rule, resources, RNG draw, frame loop or physics scan. Record bounded per-world simulation calendar days without conflating unobserved older saves with zero; partial day marked and no gap-filling outside observation scope. Use the existing data panel and local/draft/recovery/backup/undo transport; do not include cloud or alter CSV, world generators, Riverbend, public controls or live saves.

**Before implementation:** native direct and real shared-bed fixtures cover successful counts versus failed/parked, existing lifecycle conservation and undo/redo, optional/malformed old checkpoint acceptance. Compiled Wasm fixtures confirm one real ordinary emergence and one actual shared emergence after ordinary restore of a valid parked seed (restore alone must not count) in untouched simulation logic. Compare existing native/WASM replay and tree parity. Browser fixture verifies EN desktop, ZH portrait, EN landscape, expanding/collapsing history without time/RNG/canvas changes, saving/reopening correct local history, actual export/import and pre-field backup compatibility. Isolated read-only-permission GitHub Actions only; no production publishing, hardware claim, LIFE-120 reclassification or official branch edits.

## v0.1.271 本机导出

结籽（原位／枝条）和发芽（直接／同床）共用一份按模拟日升序的 CSV，但保留各自的覆盖范围、起止 tick 与部分日。共用日期显示不表示同一枚种子、同一母体、同批发芽率或未观测日为零。CSV 只含已记录的汇总，自原本地观测读取；不用新存档字段，也不发到云端。

实际公网 55 个静态文件和 4 个入口对应构建提交 `03fcd5dff486997eb6abbe309c1d812ae198477f`。取回精确字节后，离线 Chromium 的中／英三视口验证 300／450 格。分开两组真实测试：一组产生原位 1、枝条 13 颗新籽；另一组第 0 步已放置 16 粒草籽，第 8 步实有 9 次直接发芽、7 粒种子余下、0 新结籽，水量 80、矿物 96 各自守恒。导出值与真实观测一致，未推进时钟、修改撤销、随机状态或原世界。[正式构建](https://github.com/SeptYagu/sandspiel/actions/runs/50722385867)／[公网验收](https://github.com/SeptYagu/sandspiel/actions/runs/50726389273)。未作实体触屏或性能验收。

## v0.1.272 按需检查现存草籽

在「数据 → 草本结籽记录 → 检查现存草籽」只在点击时读取当前世界。每枚可见草籽只计入引擎当前先遇到的一个限制：种床、水分、矿物、温度、覆盖、火／熔岩或过龄；通过条件是可以尝试发芽，不预测个体结果、不计算发芽率。同床暂存的真实草籽单列，不统计暂存的有机质。采样保存于该界面，不写进世界存档；修改或切换世界使旧读数失效，继续模拟时明确标为以前的采样。

原生和 WASM 104 个原有回放检查点匹配；原生条件样本 36 粒可见（八类分别 1 至 8 粒）、1 粒同床暂存，检查前后真实格点、热场、时间、随机与物料不变。正式构建 fcf0675723d40fd880c365e71b1b561ef1e33979 的公网发布树 4140a444f2d74532c5b77bbd310de8294be862fe 有 55 个文件，另核对 4 个入口；隔离 Chromium 在 300／450 的 EN 桌面、ZH 竖屏及 EN 横屏复验，三组切换世界后旧读数消失，桌面确认同一步清空不沿用旧读数；未作实体设备或性能验证。[正式构建](https://github.com/SeptYagu/sandspiel/actions/runs/50729144531)／[公网验收](https://github.com/SeptYagu/sandspiel/actions/runs/50732290618)。这不改变物种规则或繁殖、寿命指标。
