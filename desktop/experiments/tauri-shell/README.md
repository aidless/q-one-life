# Tauri 2 shell 实验（2026-12-04）

目的：验证「换掉 Electron 壳能把 AppImage 再降一个数量级」这个假设。结论：**能跑通，但只降 2 倍，不是数量级**，不建议重写。

## 实测（Linux x64，本机）

| 项目 | Electron（现行） | Tauri 2 壳 | 说明 |
|---|---|---|---|
| 壳二进制 | 224M（`q-one`） | **12.6M**（`qone-shell`） | 17.8× |
| 壳 AppImage（不带 sidecar） | ≈141 MiB（189.3 − 48M sidecar 压缩后 16.9） | **79.82 MiB** | 差距被 WebKit 吃掉 |
| 完整 AppImage（含 sidecar） | **189.3 MiB**（198,496,897 B） | **96.77 MiB**（101,472,760 B） | **−48.9%** |
| 解包后目录 | 595M | 272M | Tauri 版里 `libwebkit2gtk` 91M + `libjavascriptcoregtk` 32M + `libicudata` 30M |

Tauri 壳自己只有 12.6M，但 linuxdeploy 会把系统 webkit2gtk-4.1/GTK 一起打进 AppImage（Tauri 的默认行为），所以壳层 AppImage 80 MiB。不打包 WebKit、依赖系统库的理论壳 ~13 MiB，但 **Tauri 2 要求 webkit2gtk-4.1，Ubuntu 22.04 只有 4.0**，等于放弃 22.04 用户。

## 已验证（本机实测）

- sidecar（PyInstaller onedir，48M）作为 Tauri resource 打包，Rust 主进程 spawn + stdin 握手 + 读 `{"event":"ready","port":…}`。
- 窗口加载 `http://127.0.0.1:<port>/`，**真实 Q-One 首次使用界面渲染成功**（语言选择页，中/英两卡）。
- `/api/*` 的 `x-qone-capability` 头由 `initialization_script` 注入 fetch 包装实现（Electron 用 `session.webRequest` 做同一件事）。
- `pnpm tauri build --bundles appimage` 在本机可重复构建；`APPIMAGE_EXTRACT_AND_RUN=1` 用于无 FUSE 环境。

## 未移植（真要重写才需要）

Electron 主进程的其余能力全部没有：secure store（keytar）、自动更新、文件对话框、模型下载/管理、代理抓取、迁移、单实例锁、原生菜单；以及 WebSocket/EventSource 若存在，header 注入不覆盖。按 `desktop/src` 约 5,000 行 TS 估，重写是周级工程，收益 −49% 体积 + 少一个 Chromium。

## 复现

```bash
# 1) 先按 desktop/sidecar.spec 生成 sidecar（同 CI），放到 src-tauri/sidecar/qone-life-sidecar/
# 2) 构建
cd desktop/experiments/tauri-shell
pnpm install
pnpm tauri build --bundles appimage    # 无 FUSE 时加 APPIMAGE_EXTRACT_AND_RUN=1
# 产物：src-tauri/target/release/bundle/appimage/QOne_0.8.0_amd64.AppImage
```

注意：`src-tauri/tauri.conf.json` 的 `bundle.resources` 指向 `sidecar/qone-life-sidecar`（相对 `src-tauri/`），该目录不入库（48M），构建前自行放入。

## 结论

不重写。继续在 Electron 侧压体积：本地模型按需下载、sidecar 已剥 numpy/scipy（163M→48M）、Linux 去掉 Vulkan（再省 16 MiB）。这份实验留作证据，防止以后再次把「换 Tauri」当成免费的数量级收益。
