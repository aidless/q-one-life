# q-one-life 五问审查（2026-12-04）

**层级：full**（实测取证，非静态扫描）。只读审查：本文件是唯一新增物，未改业务代码、未 commit、未 push。
基线 commit `1afd300`；宿主：Liuzewen 笔记本（x86_64，Linux，X11 `:0`，16 线程）。

## 基线（命令 → 数字，全部可复算）

| 维度 | 命令 | 结果 |
|---|---|---|
| 规模 | `git ls-files \| wc -l` | 3633 文件；跟踪体积 12.03 MB（research 3122 文件 / 6.4M、artifacts 191 / 5.2M、desktop 61、src 57、tests 44） |
| 代码行 | tokenize 去注释/文档串 | src 49 文件 **12264** 行；tests 5115；scripts 7066；desktop/src 32 个 .ts **6080** 行 |
| 测试 | `PYTHONPATH=src python3 -m pytest tests -q --co` | 272 collected + **12 个收集错误**（缺 qone_agent/qone_core，本机无 `~/.cache/qone-life-venv`） |
| 测试（可跑子集） | 忽略上述 12 文件后 `pytest -q` | **271 passed, 1 failed, 2.95s**；失败项 `test_project_lab.py:81` 系沙箱 `HOME=临时目录` 导致用户级 pytest 不可见（env 白名单见 `src/qone_life/research_factory/project_lab.py:287-311`），属环境性 |
| 静态检查 | `ruff check src/ tests/`（ruff 0.16.10） | All checks passed |
| 安装包 | `ls -l desktop/release/*.AppImage` | **248 MiB**（260,090,494 B）；deb 200 MiB；`--appimage-extract` 后 595 MB |
| 冷启动 | 隔离 `HOME`+`XDG_CONFIG_HOME`，xdotool 轮询窗口 | **4.586 / 4.757 / 5.968 s**（中位 4.76 s），窗口标题 `q-one` |
| 热启动 | 复用已存在 profile ×4 | 2.424 / 3.890 / 3.964 / 5.192 s |
| 内存 | 窗口出现后静置 3 s，进程树 RSS 求和 | **471 / 515 / 516 MB**（热启动 510–521 MB） |
| sidecar 就绪 | 直跑 `resources/sidecar/qone-life-sidecar`，stdin 握手 → stdout `ready` | **1.017 / 1.047 / 0.987 s** |
| 哈希吞吐 | 256 MiB 文件 `sha256sum` | 0.20–0.21 s → ≈**1.22 GB/s** |
| 解包构成 | `du -sh squashfs-root/*` | q-one 224M、resources 321M（sidecar 166M、app.asar.unpacked 144M、app.asar 11.7M）、resources.pak 13M、icudtl.dat 11M |

启动链路（`path:line`）：`desktop/src/main.ts:1162` `boot()` → `modelManager.initialize()`（`model-manager.ts:206` → `model-files.ts:244` 全量 sha256 校验）→ `main.ts:1180` `startSidecar()`（等 `ready`）→ `main.ts:1188` `new BrowserWindow({show:false})` → `main.ts:1206` 注册 `ready-to-show` → `main.ts:1230` `loadURL('http://127.0.0.1:<port>')` → 事件到达才 `revealWindow()`（`main.ts:452`）。**窗口出现被「sidecar 就绪 + 模型校验」串行阻塞。**

## 一、性能 ×100

**先给基线再谈倍数**：冷启动中位 **4.76 s**，其中 sidecar 就绪 **1.0 s**（直测），剩余 ≈3.7 s 是 Electron/Chromium 进程起底 + 渲染。Electron 进程起底本身 `q-one --version` 已 **0.35–0.80 s**；内存 **≈0.5 GB**；包体 **248 MiB**。

**100 倍不可达，算术在此**：100× 要求 4.76 s → **48 ms**。仅 Chromium 起来 + 建窗口页面的下限就 ≥1 s（`q-one --version` 0.35–0.8 s 且不含窗口），48 ms 在 Electron 上物理不成立。**任何写「提升 100 倍」的结论都是假的**，本条不改口径凑数。

可测的真实收益（本机可复现）：
1. **包体 -110 MB（-66% 的 sidecar）**：删 `_internal/{scipy,scipy.libs,numpy,numpy.libs,numpy-*.dist-info}` 后 sidecar 166M→**56M**，仍 `ready` 正常，`/api/bootstrap`→200、`/`→200（我复制目录实测）。依据：`src` 全仓 numpy 只有 `research_validation.py:293` 一处懒导入、scipy **0 处**；`src/qone_life/web.py` 无任何 research 引用，只有 `cli.py` 才 import `research_factory`。这是**字节层面的 66%**，不是行数。
2. **启动 -0.5 s（外推，未直测）**：默认模型 Qwen3-0.6B-Q8_0.gguf = 639,446,688 B（`desktop/src/model-files.ts:8-11`），按实测 1.22 GB/s 每次启动全量哈希 ≈0.52 s；改成 (mtime,size) 缓存或延到窗口显示后再校验可省。本机 `~/.config/Q-One/models` 为空，故未触发，标记为外推。
3. 热启动 2.4–4.0 s 说明「第二次 4.76 s 里约 1 s 是 sidecar 冷启」，进程常驻/复用可再省 ~1 s。

**裁决：×100 不采纳；可交付的是「sidecar 体积 -66%（实测）+ 启动 -0.5~1 s（部分外推）」。**

## 二、删一半代码

用 AST 取 ≥15 行函数 213 个，token 归一后相似度 ≥0.85 得 **7 对、去重可省 159 行**（`/tmp/qone-perf/dupes.py`，≈src 的 1.3%）：`web.py:753 read_iterate` ↔ `web.py:792 read_suggest`（37 行，相似度 1.0）；`measurement.py:111 _append_payload` ↔ `store.py:93 append`（0.939）；`measurement.py:25 _read_measurements` ↔ `store.py:50 _read_unlocked`（0.918）；`adversarial_review.py:73 _ask` ↔ `model_gateway.py:24 call`（0.937）；`model_gateway.py:14 make_model_call` ↔ `:24 call`（0.876）；`autopilot.py:221/226`；`research_integrity.py:92` ↔ `review_rubric.py:49`。

死代码 3 个函数（全仓 src/tests/scripts/desktop/packages 文本搜索零引用）：`encrypted_backup.py:332 write_container`、`:361 read_container`、`rebuttal_loop.py:204 render_plan_json`，约 **60 行**。

**裁决：删一半代码——做不到。** 实测可删 ≈220 行 = src 的 **1.8%**。真正可删一半的是**运行时字节**（见上节，sidecar -66%）。行数删一半只能靠砍功能：`research.py`(1328 行)+`cli.py`(1178)+`research_factory/`(6030 行) 是第二产品面（CLI 研究自动化），桌面 UI 完全不用它——但那是「删功能」不是「删重复」，按题面约束不作数。

风险与做法（只提议不执行）：重复函数合并时注意 `_read_unlocked` 的锁语义（`store.py` 已持锁时才可调用），误把加锁版替进内层会死锁；`web.py` 那两个 read_* 的差异只在过滤器参数，合并需保 `has_goals` 语义。死函数删除前 `git grep -n "write_container"` 复核（本次仅文本搜索，未跑 pyflakes 全量）。

## 三、边界与漏洞

12 个真实探针（打包 sidecar 直跑 + curl，脚本 `/tmp/qone-perf/probe.py`；`capability` 取 48 字符）：

| 探针 | 输入 | 实测输出 |
|---|---|---|
| 空握手 | 无 stdin JSON | exit 2，stdout `HANDSHAKE_INVALID missing desktop handshake` |
| 短 capability | `capability:"short"` | exit 2 `HANDSHAKE_INVALID` |
| 超长密钥 | 70 KB cloud_key | exit 2 |
| **坏 data-dir（文件）** | `--data-dir /tmp/qone-perf/f1`（普通文件） | **exit 1 + 未捕获 traceback**：`File ".../qone_life/sidecar.py", line 106, in main` → `FileExistsError: [Errno 17] File exists` → `[PYI-…] Failed to execute script 'sidecar_entry' due to unhandled exception!` |
| **不可创建目录** | `--data-dir /proc/qone-probe` | **exit 1 + 未捕获 `FileNotFoundError`**（同款 traceback） |
| 只读目录 | chmod 0555 | 仍 ready（`sidecar.py:126-127` 无条件 chmod 0700，属主可修） |
| 双实例 | 同目录第二个进程 | exit 3，`INSTANCE_ALREADY_RUNNING` |
| 无 capability | `/api/bootstrap` 无头 | 403 `DESKTOP_CAPABILITY_REQUIRED` |
| 伪造 Host | `Host: evil.example` | **400 Invalid host header**（`web.py:126` TrustedHostMiddleware） |
| 空状态 | 空数据目录 `/api/bootstrap` | 200，`{"goals":[],…"has_goals":false}` |
| 路径穿越 | `/api/documents/..%2F..%2F..%2Fetc%2Fpasswd` 与 `%2e%2e%2f` 变体 | 均 **404 RECORD_NOT_FOUND**（按 id 查库，不触文件系统） |
| 4 MB 上限 | 5 MB body | **413 REQUEST_TOO_LARGE**「单次数据不能超过4MB」（`web.py:294` 阈值 4×1024×1024） |
| 畸形/空 JSON | `{not json` / `{}` | 422 `REQUEST_VALIDATION_FAILED` / 400「目标与完成标准必须为文本」 |

**唯一真缺陷**：`--data-dir` 指向「已存在的普通文件」或「不可创建的父目录」时，`mkdir` 在 `try` 之外（`src/qone_life/sidecar.py:125`），不走 `{"event":"error",...}` 协议，直接抛 traceback + PyInstaller 崩栈。GUI 侧只能看到「sidecar 没起来」，拿不到可展示的错误码——这与该文件其余 6 处错误都用结构化事件不一致。

**打包落地（2026-12-04，`8bd45e3`）**：`desktop/sidecar.spec` 的 `excludes` 增加 `numpy`/`scipy`，本机实测
sidecar **163M → 48M**，打包后 sidecar 目录 48M、`ready` 0.89s、`/api/bootstrap` 200；AppImage
**248.0 MiB → 205.3 MiB（-42.7 MiB / -17.2%，260,090,494 → 215,304,208 B）**，从产物里解包复测 sidecar 仍 ready。

**再进一步（`932a9f0`）**：Linux 只保留 CPU 后端（`desktop/scripts/after-pack.cjs`），
Vulkan 预编译包解包 74 MB、AppImage **205.3 → 189.3 MiB（198,496,897 B）再省 16.0 MiB**；
实测 `getLlama({gpu:"auto"})` 在缺 Vulkan 时打印「falling back to using no GPU」并返回 `gpu:false`，
不抛错。代价：Linux 失去 GPU 推理（内置模型 Qwen3-0.6B，CPU 足够；如要 GPU 恢复该行即可）。

**Tauri 2 壳否证（`b3de112`）**：`desktop/experiments/tauri-shell/` 是能跑通的 Day-1 壳——
sidecar 打包为 resource、Rust spawn 握手、窗口加载真实首启界面、fetch 注入 `x-qone-capability` 头都实测通过。
但体积只从 189.3 MiB 降到 **96.77 MiB（101,472,760 B，−48.9%）**：壳二进制 12.6M vs Electron 224M，
但 linuxdeploy 把 webkit2gtk（91M）+ JavaScriptCore（32M）+ icudata（30M）打进 AppImage，壳层 AppImage 仍有 79.82 MiB。
不打包 WebKit 只省到 ~13 MiB，但 Tauri 2 要 webkit2gtk-4.1，Ubuntu 22.04 只有 4.0 → 兼容性代价。
结论：**不重写**，以后别再把这当免费数量级收益；剩余体积杠杆是本地模型按需下载。

**locale 裁剪（`1e2e732`）**：`electronLanguages: [zh-CN, en-US]`，55 个 locale pak 只留 2 个
（解包 7.8M → 192K），AppImage **189.3 → 187.2 MiB（196,266,276 B，−2.1 MiB / −1.1%）**；
累计从 248.0 MiB 到 187.2 MiB（−60.9 MiB / −24.5%）。

**整包启动冒烟（`desktop/scripts/smoke-appimage.sh`）**：新脚本把 AppImage 交给
`desktop/scripts/smoke.py` 的 `QONE_SMOKE_TEST` 协议跑真启动；本机无 FUSE 用
`APPIMAGE_EXTRACT_AND_RUN=1`。实测旧 AppImage：`QONE_SMOKE_OK`，health 200
（`"version":"0.8.0.dev0"`，storage local）；拿 `/bin/true` 冒充 AppImage 反证 exit 1。
CI 已挂 Linux 专用步骤（`AppImage launch and capability smoke`）。
**已知环境噪声**：本机 Chromium 报 `GPU process launch failed: error_code=1002`
（旧 248.0 MiB 产物同样复现，与本次裁剪无关），应用回落软件渲染、界面正常。
体积线到此收口：sidecar 48M 的 `_internal` 全是运行期依赖（cryptography 14M /
libpython 8.7M / libcrypto 5.1M / pydantic_core 4.9M），无安全可删冗余。

**已修（主会话 2026-12-04，`d19248d`）**：`mkdir/chmod` 移入 `try`，`OSError` → `{"event":"error","code":"DATA_DIR_UNUSABLE"}` + exit 2；`tests/test_sidecar_data_dir.py` 钉住（回退 HEAD 版文件可复现 FAILED，恢复即 passed）。

已读但未单测：`/api/desktop/*` 需 `x-qone-control`（`web.py:259-266`）、Origin 校验（`web.py:262`）、`/api/documents` 的 id 规范化（404 已覆盖穿越形态）。桌面端（Electron）未做独立探针：`desktop/` 无 node_modules，e2e 未跑（见未做清单）。

## 四、无限时间重审

**最贵的设计决定：Electron + PyInstaller 双运行时 + 双前端。** 代价可量化：248 MiB 包体里 224M 是 Electron、166M 是 Python sidecar，真正业务 `app.asar` 仅 11.7M；启动被拆成两段进程握手（+1.0 s）。替代方案：Tauri（Rust 外壳 + 系统 WebView，包体理论 10–20M 级）或「系统 Python + venv」侧车。**为什么现在不做**：Python 侧 12264 行 + 6030 行 research_factory 全押在 PyInstaller 上，换 Tauri 等于重写外壳与 IPC、重做 5 个平台矩阵的 CI（`.github/workflows/desktop.yml` 90 分钟超时）与更新/签名链路；而现在它**能跑、能打包、CI 全绿**。ROI 只有在「分发体积成为用户抱怨」时才转正。现在只做「剥掉 110MB 无用依赖」这一低风险子集（已实测可行）。

**第二贵：启动关键路径串行。** sidecar 就绪（1.0 s）+ 模型全量哈希（≈0.5 s 外推）都挡在 `BrowserWindow` 前面（`main.ts:1180/1188`）。替代：先显示窗口再异步校验/起 sidecar。不做的理由：现在有「未校验模型不加载」的安全叙事，异步化要把「未就绪」状态设计进 UI，改动面大于收益（0.5 s）。

**第三贵：研究数据集与产品同仓。** `research/` 3122 个文件 6.4 MB（含 `main.aux/.log/.pdf/.fdb_latexmk` 等 LaTeX 中间物）跟着产品仓走，clone/扫描/CI 都付成本。替代：拆 research 仓或 git submodule。不做的理由：这些是「研究结论可复现」的现有规范（`docs/` 68 篇与其互引），拆出去会让证据链断在仓外；且已跟踪体积仅 12 MB，不是当前痛点。

**裁决：以上三条都是「对但现在不该做」——第 1 条拆成「零风险子集（删 110MB）」立即做，2/3 记录待触发条件。**

## 五、顶级工程师打磨（3 条，小改动即可落地，本次不做）

1. ~~`sidecar.py:125` 的 `mkdir` 移入 `try`~~ → **已落地 `d19248d`**：`OSError` → `{"event":"error","code":"DATA_DIR_UNUSABLE"}` + exit 2，附带回归测试；P15/P16 探针从 traceback 变可展示错误。
2. **`Makefile` 的 `eval` 目标 fail-fast**（约 4 行）：`QONE_LIFE_PY` 回退到系统 `python3` 时，`pytest` 会以 **12 个收集错误**收场（本机实测），新手会误判「测试坏了」。改成先 `python -c "import qone_agent"` 失败即打印「先用 dev venv / pip install -e .」并 exit 1。
3. **模型校验加缓存键**（约 10 行）：`model-files.ts:244` 校验前读 `(mtime,size)` 存 `verified.json`，命中即跳过 0.52 s 哈希；收益＝每次启动省 ~0.5 s（外推值，需实测确认）。风险＝缓存被绕过时的降级策略要写清（文件 mtime 与 size 都不变即视为未变，对本地模型足够）。

## 收尾：五问裁决汇总

| 问 | 裁决 |
|---|---|
| 性能 ×100 | **不采纳**（48 ms 目标在 Electron 上物理不成立）；可交付 sidecar -110 MB 实测 + 启动 -0.5~1 s（部分外推） |
| 删一半代码 | **不采纳**（实测可删 220 行 = 1.8%）；可交付运行时字节 -66%（sidecar 166→56 MB，端点实测 200） |
| 边界与漏洞 | **1 个真缺陷**（`sidecar.py:125` 未捕获 mkdir 异常）；Host/穿越/4 MB/鉴权 4 类均被正确拒绝 |
| 无限时间重审 | 3 条「对但贵」决定，仅第 1 条的零风险子集值得现在做 |
| 打磨 | 3 条小改动（错误协议、Makefile fail-fast、校验缓存） |

**一句话总评**：这个仓的工程纪律（ruff 全绿、271 测试 3 秒跑完、错误协议化、能力令牌/主机头/体积上限）明显强于它的启动性能与打包体积；最大浪费不是代码冗余而是**打进安装包的 110 MB 用不上的 numpy/scipy**，且已被实验证明可安全剥离。

## 待办 / 未做

- **未测量**：①desktop 端 e2e（`desktop/` 无 node_modules，`pnpm install`+electron 下载 >10 分钟，按约束跳过）；②CI 全量 pytest（12 模块缺 `qone_agent`/`qone_core`，装 git 依赖超时）；③重新打包后的压缩体积（`appimagetool` 重打包 >10 分钟，故 110 MB 只报「解包口径」，不折算压缩后 MB）；④模型哈希 0.52 s 为吞吐外推，非本机实测。
- **观测（勿动）**：`git status` 有 7 项他人/并发改动（`research/pilot-agent-behavior-regression/.../main.{aux,log,pdf,tex}`、新增 `main.fdb_latexmk`/`.fls`、他人 `.github/workflows/pr-checks.yml.bak-20261205T023706Z-before-desoft`）。
- **建议下一步**：补 `desktop/` 依赖后跑 e2e 覆盖「sidecar 启动失败」路径；`desktop/` 仍有 12 个收集错误的开发依赖路径（缺 dev venv），可在 Makefile eval 目标 fail-fast（见打磨 2）。
- **清理**：`/tmp/qone-perf`（595 MB 解包树 + 两个 sidecar 副本）为本次取证临时物，可删。
