# Q-One Life

STATUS: WORK-IN-PROGRESS — not A yet. Gaps are listed under [Not A yet](#not-a-yet).

Local decision workbench for one person: record goals, options, observations, and the next step you choose.
It is not medical advice and not financial advice.
It does not execute consequential acts; a person confirms every choice, and stopping the program stops new recommendations.

[![application checks](https://github.com/aidless/q-one-life/actions/workflows/checks.yml/badge.svg)](https://github.com/aidless/q-one-life/actions/workflows/checks.yml)
[![desktop foundation](https://github.com/aidless/q-one-life/actions/workflows/desktop.yml/badge.svg)](https://github.com/aidless/q-one-life/actions/workflows/desktop.yml)
[![MIT](https://img.shields.io/badge/license-MIT-17382c.svg)](LICENSE)

The badge is the default workflow, `checks.yml`. That workflow does not start Ollama, Laya, or a cloud model. A manual workflow, `model-smoke.yml`, only checks that the local smoke script still describes itself as a connectivity check. It does not run a model either.

## Record-only path

Use Python 3.10 or newer with `portalocker` for file locking. This path needs no model or checkout of the internal packages. This writes the legacy `events.jsonl` log used by the CLI. It does not start the Chinese web app, and it does not import the web stack.

```bash
git clone https://github.com/aidless/q-one-life.git
cd q-one-life
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install portalocker==4.4.2
bash scripts/record_only_smoke.sh
```

The script records one synthetic observation, scores it as a dimension vector with no global score, and checks the hash chain. After those commands return, it prints `elapsed_seconds` and exits non-zero if the duration is 900 seconds or more. It does not kill a hung process. The clock covers this script only, not `git clone` and not a machine that still needs Python. One run is not a latency distribution.

The same CLI can record your own row. `--data-dir` goes before the subcommand. The example below is still just a number you type. It is not a measurement this program took.

```bash
PYTHONPATH=src python3 -m qone_life --data-dir "$HOME/qone-record" init
PYTHONPATH=src python3 -m qone_life --data-dir "$HOME/qone-record" add-observation \
  --domain learning --metric mathematics_hours \
  --value 1 --minimum 0 --maximum 8 \
  --source "self-report"
PYTHONPATH=src python3 -m qone_life --data-dir "$HOME/qone-record" score \
  --spec-file examples/metric-spec.json
```

## Full local app

`bash scripts/setup.sh` then `bash scripts/run.sh` installs this package and the pinned Git commits of `q-one-core` and `q-one-agent`. That step needs network access. It does not install Ollama, Laya, or model weights. The web default turns automatic recommendations on, and saving a goal can call a local model. Turn that switch off before saving a goal to record decisions, tasks, and observations without a model call; the homepage then hides recommendation cards. If the switch stays on and the model is missing, the page keeps the rule draft and shows the failure. Details, the Windows lock caveat, and the data directories are in [中文说明](#中文说明).

## Optional model path

Live Ollama or Laya checks stay outside default CI. On a machine you control, with the app already running against a data directory you can discard:

```bash
python scripts/model_smoke.py --provider ollama --output /tmp/ollama-smoke.json
```

Replace `ollama` with `laya` only when that optional package is installed. The script writes a synthetic decision. It is a connectivity receipt, not a quality or calibration result. Historical receipts under `docs/evidence/` are single runs on synthetic prompts. They stay historical.

## Not A yet

- No external validation. `research-manifest.json` keeps `experiments` empty and `external_validation` false. There is no preregistered study, independent rater, or held-out set of life outcomes in this repository.
- Model cards, rule drafts, and kernel comparisons are not evidence that a suggested action helps. See [FAILURE_MODES.md](FAILURE_MODES.md).
- Default CI installs pinned dependencies and runs fixture tests. It does not cover a live model. The full `setup.sh` install time is not claimed here.
- Windows native file locking is unverified.
- Screenshots in this repository are synthetic acceptance captures.

## Failure modes

[FAILURE_MODES.md](FAILURE_MODES.md): model wording can be labeled a recommendation without a truth check; unchanged inputs keep a card for the retry window; budget minutes are a setting minus stored estimates, not measured free time.

![合成验收截图：合成空间中的规则草案，不是模型效果或真实用户](docs/images/studio-desktop.png)

The image is a historical synthetic capture. Its pixels can differ from later copy, including the budget subtitle.

## 中文说明

**保存目标 → 你确认后，才把它放进今日安排 → 完成后由你记录结果。** 模型或规则可以提出下一步。程序不替你执行那一步。

本仓库是 Q-One 的个人应用层：中文界面、本地存储、可选的真实模型接口、备份与恢复。`q-one-core` 和 `q-one-agent` 是固定提交的内部依赖，不是另外两套独立产品。

> 普通 Agent 给出建议；Q-One 同时要求建议绑定输入、来源和可复算回执，失败时回退规则，无法验证时拒绝发布。

![Q-One architecture](docs/images/qone-evidence-runtime-architecture.png)

这是一个独立开发的消费级桌面应用与 Research Factory。Electron/TypeScript
外壳启动隐藏的 PyInstaller Python sidecar；服务只监听随机回环端口，所有
`/api/*` 请求都要求一次性 capability。没有模型时规则推荐仍能完成目标、行动、
反馈、备份和恢复；启用本地模型后，Qwen3-0.6B 也只能细化已有候选。

## 目录结构

```
q-one-life/
├── src/qone_life/          # 应用核心：web.py (FastAPI), planner.py, review.py,
│                           #   research_factory.py, suggestion.py, measurement.py …
├── desktop/                # Electron/TypeScript 外壳 + Python sidecar 启动器
├── packages/               # 内部 Python 包（与 q-one-core/q-one-agent 对接）
├── research/               # Research Factory：pilot、噪声地板、账本、报告
├── artifacts/resume-kit/   # 已生成的可复算证据（evidence.json + SHA256SUMS）
├── tests/                  # pytest 套件（应用 + 研究工厂）
├── scripts/                # setup.sh / run.sh / cleanroom-check.sh / 证据生成
├── docs/                   # 蓝图、使用指南、验收、简历包、博客草稿
└── examples/               # 合成模型与演示输入
```

## 当前证据

| 范围 | 已验证 |
|---|---|
| Python | pytest 178 + 32 subtests；unittest 88 |
| Desktop | TypeScript 单测 42；真实 sidecar + Qwen Electron E2E 5（2 个核心闭环、2 个 benchmark、1 个截图采集） |
| 工程验收 | 6 个固定任务，规则与本地模型均为 6/6 目标匹配、trace 绑定、可执行步骤 |
| Research Factory | 17 pilots；29/29 当前引用键解析；85 个未闭合 claim 被阻止进入发布候选 |
| 发布状态 | Linux x64 unsigned-internal；**未签名、未公证、未公开发布** |

- 三分钟演示脚本：[docs/demo/QONE_3_MINUTE_DEMO.zh-CN.md](docs/demo/QONE_3_MINUTE_DEMO.zh-CN.md)
- 简历条目与面试要点：[docs/career/QONE_RESUME_PACK.zh-CN.md](docs/career/QONE_RESUME_PACK.zh-CN.md)
- 真实界面截图：[artifacts/resume-kit/demo/](artifacts/resume-kit/demo/)
- 可复算证据与哈希：[artifacts/resume-kit/evidence.json](artifacts/resume-kit/evidence.json)
- 技术文章草稿：[为什么本地 Agent 需要证据门](docs/blog/2026-10-28-why-local-agents-need-evidence-gates.zh-CN.md)
- 技术定位与 `q-one-core`、`q-one-agent` 的关系：[完整蓝图](docs/BLUEPRINT.zh-CN.md)

```bash
# 从源码复制到无冒号路径，重新安装并运行 Python、桌面单测与完整真实 E2E
QONE_CLEANROOM_E2E=1 \
QONE_RUN_RESUME_BENCHMARK=1 \
QONE_CAPTURE_DEMO=1 \
QONE_SIDECAR_BIN=/absolute/path/to/qone-life-sidecar \
QONE_E2E_LOCAL_MODEL_PATH=/absolute/path/to/Qwen3-0.6B-Q8_0.gguf \
bash scripts/cleanroom-check.sh
```

> 当前 Linux 安装包仅供内部验收，不能用“可下载”替代签名、干净机器升级、
> 回滚和三平台真机测试。工作 SQLite 数据库受操作系统 ACL 保护，加密范围是
> `.qonebackup` 备份容器，不是端到端加密。

![Decision Studio（历史网页验收数据）](docs/images/studio-desktop.png)

v0.4 首页以一个优先行动为中心：具体第一步、完成标准、可展开的依据，以及当天的计划预算。其他建议收为备选项。详见 [Decision Studio 改版与验收](docs/DECISION_STUDIO.zh-CN.md)。上面的截图是当时的合成验收画面。

## 证明什么 / 不证明什么

**证明什么（本仓库可复算）**：这是一个本地优先、证据可审计的个人决策 Agent。它把「建议必须绑定输入、来源与可复算回执」做成运行时约束：规则路径在没有模型时仍能完成目标、行动、反馈、备份与恢复；本地模型只细化已有候选；自动推荐在服务运行期间工作，数据默认留在本地。上述行为由 `tests/` 的 pytest 套件与桌面单测/E2E 覆盖，测试计数与运行命令见下方「复算」。

**不证明什么（诚实性边界）**：
- 不是外部效度研究、用户研究或收益声明。六任务基准是**本地工程验收检查**，不是推荐质量、留存或科学有效性的证据。
- 未签名、未公证、未公开发布；未做三平台真机/干净机器升级与回滚验证。
- 工作 SQLite 数据库受操作系统 ACL 保护，但**不是端到端加密**；加密范围只覆盖 `.qonebackup` 备份容器。
- 合成体验文件不代表真实用户数据，不证明真实推荐有效；样本不足或方案无法区分时保持未知，不猜测。
- 论文尚未达到发表就绪；Research Factory 的 source-identity 与独立方法评审仍阻塞。

## 复算

测试与证据均从仓库内的实际文件/命令重算，不依赖记忆：

```bash
# 1) 应用 + 研究工厂 pytest 套件（pytest 不在基础依赖里，先 pip install -e ".[dev]"；
#    实测基线：381 passed + 40 subtests，2026-12-11 干净 venv）
python3 -m pytest tests/ -q

# 2) 若用项目运行环境
bash scripts/setup.sh   # 建 venv + 固定依赖
~/.local/share/q-one-runtime/venv/bin/python -m pytest tests/ -q

# 3) 完整证据包（干净目录、真实 sidecar + Qwen 模型 E2E、六任务基准、哈希清单）
QONE_CLEANROOM_E2E=1 QONE_RUN_RESUME_BENCHMARK=1 QONE_CAPTURE_DEMO=1 \
QONE_SIDECAR_BIN=/absolute/path/to/qone-life-sidecar \
QONE_E2E_LOCAL_MODEL_PATH=/absolute/path/to/Qwen3-0.6B-Q8_0.gguf \
bash scripts/cleanroom-check.sh

# 4) 证据清单与哈希核对（evidence.json + SHA256SUMS.txt 在 artifacts/resume-kit/）
python3 scripts/build_resume_evidence.py --help
```

> 数字说明：README「当前证据」表中的 pytest 计数（178+32）来自
> `artifacts/resume-kit/evidence.json`（干净目录运行的固件快照）；本机重新运行
> `python3 -m pytest tests/ -q` 会得到当前源码的计数（2026-12-11 实测 381 passed
> + 40 subtests，需先 `pip install -e ".[dev]"` 或跑 `scripts/setup.sh` 装 pytest）。两者都是真实运行输出，差异来自源码在快照之后的演进。

## 自动推荐怎样工作

只需先保存一个目标及完成标准。你不需要先创建决策、填写备选方案或点击“获取建议”。服务启动、目标/任务/近期观察变化以及跨日时，后台会检查当前状态并自动更新推荐，首页自动显示结果。显示不等于执行。

- 默认使用本机 Ollama 生成具体小步骤，也可选 Laya 对已有候选排序。两者都是可选项。
- 每条推荐展示行动、第一步、完成标准、预计投入时间、依据和来源；采纳后加入今日重点，完成后继续推荐下一步。
- 设置每日计划预算。已采纳的估计分钟会从当天预算扣除。“今天忽略”的项目当天不重复打扰，相关目标或进展改变后可重新参与推荐。
- 本地模型失败时明确显示规则建议与原因；数据不变时缓存结果，默认 6 小时重评，失败后至少 5 分钟再试。缓存的含义见 [FAILURE_MODES.md](FAILURE_MODES.md)。
- 自动推荐在**服务运行期间**工作。网页关闭后后台仍运行；停止程序后暂停调度。远程模型沿用手动预览确认流程，不自动上传个人目标。

初始每日 90 分钟只是可修改的计划预算，不是系统测量到的真实空闲时间。现有决策空间继续保留，用于你希望明确比较选项、保存事前判断和回看结果的事项。

### 在本机运行

已实测 Linux + Python 3.12。代码要求 Python 3.10 及以上；Windows 原生并发文件锁尚未验证，建议使用 WSL。无需前端构建工具或在线账号。安装本身需要网络，用来拉取上面两个固定的 Git 依赖。

```bash
git clone https://github.com/aidless/q-one-life.git
cd q-one-life
bash scripts/setup.sh
bash scripts/run.sh
```

浏览器打开 **http://127.0.0.1:8765**。在启动窗口按 **Ctrl+C** 停止，下次运行数据会保留。安装脚本优先使用已安装的 uv，否则使用 pip；先安装固定提交的两个内部依赖，再安装本应用。默认运行环境位于 `~/.local/share/q-one-runtime/venv`，个人数据位于 `~/.local/share/q-one`，都在仓库外。

```bash
# 自定义运行环境、数据目录或端口
QONE_VENV="$HOME/.venvs/qone" bash scripts/setup.sh
QONE_VENV="$HOME/.venvs/qone" QONE_HOME="$HOME/qone-private" bash scripts/run.sh --port 8766
```

没有模型也能在网页里记录自己的判断、任务、观察和复盘。默认会尝试自动推荐；要避免调用本机模型，先在设置里关掉自动推荐再保存目标。模型失败会显示错误并保留记录。只想写观察日志、不启动网页时，用上面的 record-only 路径。

### 选择模型

- **Ollama**：安装并启动 [Ollama](https://docs.ollama.com/quickstart)，下载适合自己机器的模型。默认地址 `http://127.0.0.1:11434`、默认名称 `qwen3:8b`，可在设置页更换。Q-One 不自动启动、重启或安装共享模型服务。
- **Laya**：可选安装 `"$HOME/.local/share/q-one-runtime/venv/bin/python" -m pip install 'laya==0.4.14'`。PyTorch 和权重可能占用数 GB，基础安装不包含它们。默认使用固定版本的多语言权重，每次推理通过独立进程加载、完成后释放内存。首次使用会从 Hugging Face 下载；离线时可填写完整权重目录。超过完整输入预算会报错，需缩短内容或换模型。
- **云端兼容接口**：在设置页填写基础地址（通常以 `/v1` 结尾）、模型名和密钥，服务需支持 Chat Completions 与 JSON 输出。每次远程调用前会展示发送内容，并将确认绑定到当前内容、地址和模型；服务兼容性需实际验证。

v0.3 已实测保存目标后由 Qwen3:8B 自动生成推荐；此前 v0.2 的 Laya 真实调用也已保存回执。这些是合成输入上的连接记录，不是效果评估。新主动排序路径的 Laya 协议使用夹具验证；云端使用接口夹具验证协议，**尚未做真实云端调用**。Laya 的选择分数、生成模型自报的推荐强度都不是行动成功概率。全部最终选择由人确认。

### 可以做什么

- 目标与自动推荐：目标、完成标准、领域、优先级和期限；保存后后台生成建议，保存当前推荐的采纳或忽略状态。

- 决策：2—8 个选项、成功标准、回看时间、事前判断、模型建议、人工选择、结果与事件记录。
- 行动：确认决策后自动加入任务，也可单独添加；任务完成勾选和决策结果分别记录。
- 观察：指标定义固定，支持越高越好、越低越好、接近目标值；记录可更正、历史保留。7/30/90 天窗口分别统计数量、覆盖和范围内得分，缺失保持为空。
- 资料：粘贴个人笔记，按关键词与中文二元词片段检索来源和正文片段。它是简易词法检索，未验证资料的真实性。
- 复盘：保存自己的观察与下一步，同时冻结当时的指标及决策报告。决策报告是全部历史，观察按所选时间窗口统计。
- 数据：默认本地保存；下载私有备份、导出移除自由文本的摘要、在空空间恢复。接口密钥不进入页面响应和备份。

### 文档与验证

- [失败模式](FAILURE_MODES.md)
- [v0.4 产品界面与执行说明](docs/DECISION_STUDIO.zh-CN.md)
- [完整蓝图、架构、流程和后续路线](docs/BLUEPRINT.zh-CN.md)
- [详细使用文档与注意事项](docs/USER_GUIDE.zh-CN.md)
- [v0.3 自动推荐验收与证据](docs/AUTOMATIC_RECOMMENDATIONS.zh-CN.md)
- [v0.2 历史验收记录](docs/ACCEPTANCE.zh-CN.md)
- [多学科融合研究路线](docs/SYNTHESIS_IMPLEMENTATION.zh-CN.md)
- [论文与技术来源库](https://github.com/aidless/q-one-core/tree/main/literature)

```bash
# 已安装应用的环境中运行。应用测试使用明确标注的模型夹具，不连接 Ollama。
python -m unittest discover -s tests -v
# 不安装内部依赖时，只跑记录路径与一致性检查：
bash scripts/record_only_smoke.sh
python scripts/check_drift.py
```

MIT 开源。第三方模型及依赖按各自许可证使用。本应用不训练新的基础模型，也不把一个人合成为一个“人生总分”。

早期 `init / add-observation / score / review / export / verify` 命令仍保留，用于原有 `events.jsonl` 数据格式；网页使用独立的 SQLite 与决策账本，**不会自动导入旧 CLI 数据**。请分别备份，详情见使用文档。

### 0.5：从个人状态到有条件推荐

新增目标树、价值取舍、资源账户与历史变化预测，并接入首页推荐、完整资源承诺和 v3 备份。样本不足或方案无法区分时保持未知。合成体验文件不代表你的真实数据，也不证明真实推荐有效。

[使用与接口说明](docs/LIFE_SYSTEM.zh-CN.md) · [合成模型](examples/adaptive.synthetic.json) · [内核设计](https://github.com/aidless/q-one-core/blob/main/docs/LIFE_KERNEL.zh-CN.md) · [进阶路线](https://github.com/aidless/q-one-core/blob/main/docs/ADVANCED_ROADMAP.zh-CN.md)

### 0.6：校准候选影子评测

可用本地接口或 `system-inspect --replay --calibration-shadow` 对照在线校准候选。候选在突变场景未通过采用条件，保持独立评测，不改变推荐或保存的模型。

[使用说明](docs/LIFE_SYSTEM.zh-CN.md) · [技术来源、对照与未采用原因](https://github.com/aidless/q-one-core/blob/main/docs/CALIBRATION_EVALUATION.zh-CN.md)

### 本地结果反馈 0.7

在「观察与指标」登记当前数量观察和固定窗口的实际行动结果，后续推荐读取新证据，无需手改整份模型数据。事前信息缺失、部分执行、重复窗口或过期版本会拒绝保存；采纳/完成待办不会被当作结果标签。数据留在原有本地私有空间与备份中。

[使用方式、时间约束与验证](docs/OUTCOME_INTAKE.zh-CN.md) · [功能基线、来源与合成验收](artifacts/outcome-intake/v1/)

### 证据冲突门 0.7.1

同一结果时点的未解决冲突或失效事前引用现在会在学习资格层被原子排除，首页会显示被排除的学习记录和原因；历史回放使用同一切点。原始输入、行动定义、资源承诺和人工授权保持不变。

[核心规则、冻结反例与限制](https://github.com/aidless/q-one-core/blob/main/docs/EVIDENCE_GATE.zh-CN.md) · [安装后合成验收](docs/evidence/evidence-gate-installed-acceptance-20261026.json) · [对应内核提交](https://github.com/aidless/q-one-core/commit/c0c0309d0bfedcfc528337d2f71de64cee730b68)
