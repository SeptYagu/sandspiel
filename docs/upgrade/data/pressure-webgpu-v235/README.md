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
