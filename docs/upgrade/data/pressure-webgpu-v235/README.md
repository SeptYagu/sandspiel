# v235：WebGPU 风压半精度差异与内区试验

公网 v0.1.235 仍为源码 `46af4acbc57b4aa86c6b70a82e15fb527edc22e5`（[正式 Actions](https://github.com/SeptYagu/sandspiel/actions/runs/49683073240)）。本诊断只运行独立夹具，不构建或改变游戏。

## 精确性

Windows Edge 145.0.3800.97；非回退 Intel UHD 630 与 NVIDIA GTX 1070 Ti，WebGL ANGLE 均确认同一张卡。WebGL 对照复用公开路径的 2×2 打包取邻与 `RGBA16F` 落盘表达式，分别读回 1、5、25 轮。同一输入的 CPU RNE 参考先通过原始夹具每 5 轮哈希。两设备的以下结果一致：

| 网格 | 标准 WebGPU 对 WebGL：1／5／25 轮不同半字 | 标准 WebGPU 对 CPU RNE：1／5／25 轮不同半字 |
| --- | ---: | ---: |
| 300×300 | 0／0／0 | 38,687／84,166／86,665 |
| 450×450 | 0／0／0 | 84,944／196,273／198,731 |

首轮所有差值均为差一个半精度编码、向零的方向。显式改用最近偶数舍入（RNE）对照后，17×13、300×300、450×450 均与 CPU RNE 在 1、5、25 轮一致，却不再与已发布的 WebGL 存储行为一致。这定位了先前哈希差异，不能将 RNE 当作修复引入生产，也不据此推断其他浏览器或显卡的舍入规则。17×13 没有 WebGL 对照。当前数据仅覆盖合成压力场，不包含完整风步、裁剪区切换、渲染或存档。

## Intel 内核计时

以两张卡一致的实际 WebGL 第 25 轮哈希为门槛，校验标准和内区 WGSL 输出，成功后才启用 timestamp-query。15 对交替顺序，不计预热、上传及完整游戏调度。GPU 时间为 25 轮压力更新：

| 网格 | 标准 P50→内区 P50 | 标准 P95→内区 P95 |
| --- | ---: | ---: |
| 300×300 | 8.061→5.964 ms | 8.126→6.029 ms |
| 450×450 | 13.631→10.158 ms | 13.697→10.224 ms |

内区筛选对该 WGSL 内核有收益，但候选的压力阶段本身已超出 5×／10× 的完整物理步预算，不能落地或签收倍速。也不能用前一轮另一套负载的 WebGL 计时作同负载的直接比较。下一步先对同夹具获取 WebGL GPU 定时，再筛更轻的 GPU 内核或降低整个风场提交／读回成本；必须保持原路径同一步数结果，并在真机测全流程。

## 复跑证据

原始 [夹具](checks.json.gz) SHA-256 `424ee33eebd2c91ba0877885cc93c49a627f46f44eb09cadcbf0df7c658063bc`。从本目录运行 `node classify.cjs <adapter LUID>`（`DOT_PLAYWRIGHT` 指向 Playwright，Edge 既有安装；不读日常浏览器配置，无外部请求）。计时在单独子目录，用 `capture-gl-oracle.cjs` 根据两份通过对照的原始 JSON 生成专用夹具，把两份 WGSL 和 `timed-pair-standalone.cjs` 放在该子目录。记录文件仅包含内核采样，不能代替正式验收。

- [classify-intel.json](classify-intel.json)：`e415c425b9e120f82bfcf51c308743c2ef2a4e2c8dae751a9273b747dd0b527c`
- [classify-nvidia.json](classify-nvidia.json)：`c0f0887115e943f358fdefe1f504e17dc9e8569538d1173b3ee4a0bf4761e49a`
- [timing-gl-reference/timing-intel.json](timing-gl-reference/timing-intel.json)：`a3a26ffb4f414fbb75915f0aa1562842d8c33a4de7796bb85a4e56dd4d624028`

## 同输入 WebGL 对照与同步读回筛查

同一块 UHD 630、同一 Edge 145.0.3800.97，ANGLE D3D11 使用与上文相同的压力输入和初值。WebGL 分别预热 3 次、用不相交计时查询测 15 次 25 轮 packed RGBA16F；计时的前后用相同 SHA-256 验证压力结果，无 disjoint 或无效样本。此处计的是压力绘制，不包含上传、待转移读回、渲染和完整物理步。对照 WebGPU 是此前同一设备、同一输入的独立运行，不是两种 API 混在同一测试回合。

| 网格 | WebGL P50 / P95 | WebGPU 内区 P50 / P95 |
| --- | ---: | ---: |
| 300×300 | 1.484 / 1.515 ms | 5.964 / 6.029 ms |
| 450×450 | 3.044 / 3.099 ms | 10.158 / 10.224 ms |

对应 450 格内核约慢 3.34 倍，300 格约慢 4.02 倍。不采用目前的 5 轮分块 WebGPU 设计；它虽与 WebGL 的输出一致，却不是实现目标倍率的路径。不要把结果推广到所有 WebGPU 实现。

独立同步读回微基准用合成 RGBA8 风图、每场景 30 对 A/B 与 B/A 交替，比较直接 readPixels 到 CPU 与预分配 PBO 后立即同步 getBufferSubData。每一对完整字节一致，并有 CPU 逐对抽点校验。两者没有增加等待回合，提交绘制到完成读回的 P50（直接／PBO）分别为 300 全幅 1.1／1.1 ms、450 全幅 1.6／1.5 ms、450 裁剪 181×197 为 0.8／0.8 ms；450 全幅 P95 从 1.8 增至 2.0 ms，不支持游戏默认改用 PBO。合成图无完整风场、无 WASM、无用户输入，不能推算游戏吞吐。

复跑：先按上段生成计时子目录的 WebGL 参考夹具，再在该目录运行 `node gl-timing.cjs`。`node read-path-probe.cjs` 独立于压力夹具。两脚本是 Intel 本机诊断，其他设备须在脚本中明确适配并验证真实渲染器。

- [WebGL 压力原始数据](timing-gl-reference/gl-timing.json)：`60da027058f090101972d38304619c8de4c68f57321f7b31a34d10fdcdc66659`。
- [同步读回原始数据](timing-gl-reference/read-path-probe.json)：`7927f1c61afc22adf402783a980b18c18561d620738ea8787c71f68ec4346802`。
- 接下来在完整 v235 布局量化调用顺序、队列等待和 GPU 服务时间，再判断是否值得把 CPU 模拟与风场命令放进同一工作线程；先证明同一步数输出、手势、单步和保存恢复，不进入正式构建或公网。
