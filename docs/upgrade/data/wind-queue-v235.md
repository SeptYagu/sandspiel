# v235 450 格风场：Worker 等待归因

用[隔离 Actions 产物](https://github.com/SeptYagu/sandspiel/actions/runs/49694268622)，源码 `95c7c7c091eb220fe4c447e3488ddc6ec82f909f`，归档 SHA-256 `d25d832bb7edb52f335460d8f18c7e770e55fb439fd5d40da12b0e03d87951b8`。在同一 Windows Edge 145.0.3800.97、UHD 630、ANGLE D3D11 依次执行常规→内区、内区→常规。每臂 450 格、选择 10×、固定 320 个物理步；每臂 36 个记录样本均实际读回 450×450，另有不打 Worker 探针的对照。同一步数的 20 个校验点中，完整 WASM 元胞、风包、资源、生态、天气和随机状态一致。不是 60 秒或 15 分钟真机验收，不替代已有持续步速记录。

| 顺序 | 路径 | 被前一步处理占用 | 无法归因的入队等待 | readPixels 调用墙钟 | 回包到主线程 | 总往返 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 正序 | 常规 | 6.4 / 7.9 | 0.1 / 0.4 | 6.9 / 8.5 | 0.1 / 0.2 | 13.8 / 16.9 |
| 正序 | 内区 | 5.7 / 7.8 | 0.1 / 0.4 | 6.1 / 7.4 | 0.1 / 0.2 | 12.2 / 15.8 |
| 倒序 | 内区 | 5.7 / 6.6 | 0.1 / 0.4 | 6.1 / 7.2 | 0.2 / 1.3 | 12.4 / 14.1 |
| 倒序 | 常规 | 6.5 / 8.7 | 0.1 / 0.5 | 6.9 / 9.6 | 0 / 0.3 | 13.9 / 19.9 |

每组为 P50 / P95，单位毫秒。读回调用墙钟包含等待已提交 GPU 命令，不等于显存或总线复制时间；入队前被占用的等待是前一步仍在处理，不应记为消息复制。内区把两对读回 P50 从 6.9 ms 降至 6.1 ms；消息回传 P50 为 0–0.2 ms，倒序内区 P95 有 1.3 ms 尾部。主线程相邻 WASM 步中位约 0.4–0.5 ms。正序未打 Worker 探针总回放 2487.1→2369.7ms，倒序 2509.0→2231.2 ms；这些是短诊断，不作为持续倍速。

此结果不支持把重写线程架构作为优先提速措施。优先减少同一步 GPU 关键路径或缩小实际计算范围，但只接受相同压力迭代、物理精度、输入和完整状态结果的变更。公网仍为 v235。

[汇总数据](wind-queue-v235.summary.json)；各原始 JSON SHA-256：
- `trace-worker-aligned-forward.json`：`baf3d2a2ff6be319e76e7dde9880d99cef5f581bd5dea377f1270091ef768477`
- `trace-worker-interior-forward.json`：`bab2637c7b0f919caf252d9ab8ba97c98fcbc3e3dda6b8d15fc4a74e447f238b`
- `trace-worker-interior-reverse.json`：`feea5bb73d1d12d20501090082ffb16deab1b051ab22ced94d3e073859faa2b3`
- `trace-worker-aligned-reverse.json`：`7489aa986adc24f91e6c890fa0f1325f00316bb15585dcc79204fe60fa985f62`
总文件 `pair.json` SHA-256：`e33ea84fbe7ebc2df8299f23c91310d19adfc56d971ae055dfdc85570ec75106`。
