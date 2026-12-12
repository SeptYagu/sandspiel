# 生态沙盒 · 私人云存档（接入候选）

普通用户仍用浏览器存档，不用登录。站主从世界菜单录入一次独立密码；会话有效期 14 天，可以主动退出。新浏览器需要重新登录。首次仅手动上传选中的世界，随后自动同步已绑定的世界，不会把所有历史世界自动传上去。小棒只存档，不运行游戏。

## 文件
- `store.py`：SQLite，单人、多世界，条件写入与上一份快照。
- `service.py`：同域 HTTPS 反代后的单账号 API，仅监听回环地址。没有初始密码、公共注册或远程设置接口。
- `cloud-sync.mjs`、`cloud-panel.mjs`：同步层和密码表单。由现有世界菜单提供一个长期挂载容器与本地世界适配器。
- 测试文件是独立测试，不要发布到沙盒或设备。

## 与另一份沙盒工作区对接
当前工作区有尚未提交的 `js/worlds.js` 改动；等双方对齐格式后再合并。实现 `readLocal`（取已提交的 metadata + snapshot）、`getLink/setLink`（浏览器中保存两份版本号）、`pendingIds`（找已绑定且本机版本超过上次上传的世界）、`onLocalSave`（提交成功后发出对应世界 ID）、`currentId/openLocal`（走原游戏的切换流程）、`importLocal`（验证格式后原子写入本机；仍在游戏里打开的世界不可热覆盖）。初版只接受 format 5，若另一位 AI 调整世界格式，先用新格式验证或迁移，不让未知快照通过。原版格式中 cells 是每格 4 字节，heat 是每格 2 字节，小端；两者以 Base64 传输，保留 tick 和生态趋势。不把原游戏没有保存的撤销栈当成已同步。

当地准备服务器时，用服务专用低权限账号在非网页目录运行 `python3 service.py init --directory <目录>` 交互设置单独密码，不在对话、命令行参数或代码里填密码。`serve` 只接受 `https://...` 的实际公开 Origin。反代只转发 `/save-api/`、保留公开 Host、关闭缓存，后端端口保持回环绑定。先用模拟账号确认匿名/跨站均不能读写，真实登录验收后才接正式世界。保持当前自动发布规则不变。

离线期间照常本地保存；上线后从本机的待同步版本继续。双方修改同一世界时拒绝覆盖，用户可把云端版本作为另一份世界打开。不能用最后修改时间强制覆盖。

## 验证

进入这个目录运行 `python -m unittest -v` 和 `node test_sync.mjs`。可选浏览器验收：在本目录以 `npm install --prefix test --ignore-scripts playwright @sparticuz/chromium` 准备测试依赖，在同一网络环境里分别运行 `python browser_fixture.py` 和 `node test_browser.mjs`。浏览器测试使用模拟存档和隔离示例密码；不要把测试文件部署到小棒。

## 游戏内接入

世界菜单每次打开先请求 `/save-api/session`；只有该地址真的由本服务回答（200 且为 JSON），菜单底部才出现「云存档」区。没有反代的静态站、以及未登录的访客，看到的仍然只有浏览器存档，不会出现一个永远登不进去的表单。

- `js/cloud-save.js`：可用性探测与面板挂载（一次菜单一个长期实例，关闭菜单即卸载）。
- `js/components/worldMenu.js`：在世界菜单内提供挂载容器。
- `js/worlds.js` 的 `cloudAdapter`：实现 `readLocal`、`getLink/setLink`、`pendingIds`、`onLocalSave`、`currentId/openLocal`、`importLocal`。只接受 format 5；导入前校验物种、动物寄存器、温度、时钟与观测样本，然后在一个 IndexedDB 事务里原子写入；正在打开的世界不会被热覆盖，而是先冻结保存、写入后整页重载。

游戏级验收（在云端验证环境中先把已通过 GitHub Actions 的确切版本放到 `dist/`；不在本机或小棒编译）：

```sh
npm install --prefix test --ignore-scripts playwright && npx playwright install chromium
node test_game.mjs        # 自带 Node 同源前端 + 代理，并拉起 game_service.py
```

覆盖：菜单出现云存档区、登录、上传当前世界、本机有改动时拒绝覆盖、另存云端副本、另一浏览器恢复（细胞/温度/时钟一致）、退出后会话失效、未登录看不到列表。`game_service.py` 只用于本机，使用临时目录里的隔离密码。

一次登录要做 600k 次 PBKDF2：本机约 0.6 秒，软件渲染的无头浏览器下实测 2 秒以上；小棒这类 ARM 设备会更慢。这是每次新登录的一次性开销，期间面板显示「正在检查登录状态」。如果嫌慢，只能调低 `service.py` 的 `ITERATIONS`，属于安全强度取舍，不要顺手改。

本分支只交付接入候选，不默认启用或替换当前沙盒。未改动游戏模拟、主线和发布配置。

## 可选模拟检查点

升级的读写服务在 `GET /save-api/session` 返回 `checkpoint: 2`。保留 format 5，原存档可读写。支持的客户端额外发送 `random`（两个 32 位随机流位置及偶数调度相位）和 `birth`（每格一个小端 16 位出生戳的 Base64）。新版另外保存 CPU 粗尺度天气状态，不包含 GPU 流体纹理。未声明能力的旧服务仍只收旧字段；旧客户端不能覆盖一个已具有新检查点的云端版本。450×450 的满量存档约 2.16 MB（不含少量图表和版本信息），只给该存档反代路由留足请求体上限。数据库也继续保存上一版，部署不重置口令、会话或存档。
