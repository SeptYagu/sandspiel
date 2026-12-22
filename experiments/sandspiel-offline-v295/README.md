# Sandspiel 沙盒离线版 · v0.1.295

解压整个文件夹，保留 `site` 和 `offline-manifest.json`。Windows 双击
`Start-Windows.cmd`；也可在这个文件夹运行 `python3 run_offline.py`
（Windows 可用 `py -3 run_offline.py`）。需要 Python 3 和桌面浏览器。
浏览器通常会自动打开；也可以打开 `http://127.0.0.1:17895/`。关闭
终端或按 Ctrl+C 停止。若端口被占用，先关闭已有的离线沙盒窗口所在终端。

下载并解压后，运行时不需要互联网。启动器先校验 55 个正式公开文件，
只监听本机，不提供云接口、不上传任何存档。世界仍保存在同一浏览器的
本机离线地址中；不要用隐私窗口保存长期世界。已有线上存档请先在原站
导出本机备份，再在离线页面导入；两个地址的世界列表不会自动相互复制。
请先下载需要带走的备份，再停止启动器。

在终端运行 `python3 run_offline.py --verify` 可以只检查文件、不打开浏览器。
浏览器测试为受限外网环境中的真实 Chromium 本机服务、绘制、模拟、
重开与备份。移动触控和设备实际 5×/10× 不在此验收范围。

正式源：`3cae74d1886f17a5aa2c2f352f0f632be2ef39f4`；
静态发布：`322196ebed9f72fae5ceaeb8caca32b70fe46a3e`。
[正式构建](https://github.com/SeptYagu/sandspiel/actions/runs/50973365987) ·
[实际公网验收](https://github.com/SeptYagu/sandspiel/actions/runs/50978080211)。
这不是新的生态或速度版本；许可证见 `site/LICENSE.txt`。
