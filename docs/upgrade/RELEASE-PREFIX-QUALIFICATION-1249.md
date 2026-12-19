# Sandspiel 分批发布预检（未发布）

2026-12-19 12:54 UTC。三个后继补丁分别作为真实单父源码提交构建。相对于前缀一，没有引入验证专用工作流、脚本或其他实验。首个 OBS01 候选保留其已存在的隔离预览工作流。

| 顺序 | 内容 | 准备好的准确源码（不可跳级） | 验证 |
|---|---|---|---|
| 1 | 草籽实际发芽观测 | [bbc2915cba0352db5eca21be1ba0c001f3d6d919](https://github.com/SeptYagu/sandspiel/commit/bbc2915cba0352db5eca21be1ba0c001f3d6d919) | [OBS01 原始确切源码验收](https://github.com/SeptYagu/sandspiel/actions/runs/50444959909) |
| 2 | 坏备份错误不污染有效世界保存状态 | [eddc2670d5ad7c0c881530bc1374ed9b15067360](https://github.com/SeptYagu/sandspiel/commit/eddc2670d5ad7c0c881530bc1374ed9b15067360) | [前缀构建及验收产物](https://github.com/SeptYagu/sandspiel/actions/runs/50489684401/artifacts/17310925016) |
| 3 | 恢复屏幕屏蔽背景撤销/重做 | [045c330529564074a740c497200d2e0da6187445](https://github.com/SeptYagu/sandspiel/commit/045c330529564074a740c497200d2e0da6187445) | [前缀构建及验收产物](https://github.com/SeptYagu/sandspiel/actions/runs/50489684401/artifacts/17310601559) |
| 4 | 小温差等温线 | [a28c74f5621bf91ab2a431c9adac3f710dcaad72](https://github.com/SeptYagu/sandspiel/commit/a28c74f5621bf91ab2a431c9adac3f710dcaad72) | [前缀构建及验收产物](https://github.com/SeptYagu/sandspiel/actions/runs/50489684401/artifacts/17310057962) |

[预检流水线](https://github.com/SeptYagu/sandspiel/actions/runs/50489684401) 的工作流提交为 fdb400f4abfc1d5378094ab74a3a2e2513616569，**不是发布源码**。三个作业分别检出上述第二、三、四个确切 SHA，验证只有一个父提交、只有一个运行文件变化，然后从该 SHA 编译并核实嵌入的版本标记。每路运行草本发芽观测、真实 WASM 入土/共享床检查、世界备份及三种布局草本浏览器用例；全部对照 v264 实际静态文件测试错误/有效备份；后两路测试真实 WebGL 上下文丢失及撤销；最后一路同时运行小温差、均温及宽温差对照。三路全过。不以无头浏览器或窄屏布局代替手机真机，不作性能、生态寿命或实机迁移声明。

截至预检，master 仍 f569e5b9a0734df15981a7d3704f3e516dd8a25e；uz801-dist 仍 ed38f6b8999ea39a64497506be145d1908e4fc86。河湾非并行窗口完成后由主维护者逐个核对前一版 SHA，按顺序发布；每一级必须等该准确源码的正式 GitHub Actions、公网版本标记、静态树与针对性回归通过，再发下一级。预检不生成正式发布或授权跳过任何一项；本报告不要合入发布前缀。
