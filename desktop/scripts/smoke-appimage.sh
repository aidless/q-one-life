#!/usr/bin/env bash
# 对打包好的 Linux AppImage 做一次真实启动冒烟：走 desktop/scripts/smoke.py 的
# QONE_SMOKE_TEST 协议（主进程在 sidecar 就绪并盖好 capability 后打印 QONE_SMOKE_OK）。
# 用法：desktop/scripts/smoke-appimage.sh [release/*.AppImage]
# 退出码：0 通过；1 启动/协议失败；2 找不到产物。
set -euo pipefail

# 先按调用者当前目录解析参数，再切到 desktop/，避免相对路径被 cd 改坏。
requested="${1:-}"
if [[ -n "${requested}" ]]; then
  requested="$(cd "$(dirname "${requested}")" && pwd)/$(basename "${requested}")"
fi
cd "$(dirname "$0")/.."

appimage="${requested:-$(ls -t release/*.AppImage 2>/dev/null | head -1 || true)}"
if [[ -z "${appimage}" || ! -f "${appimage}" ]]; then
  echo "未找到 AppImage：${appimage:-release/*.AppImage}" >&2
  exit 2
fi

python="${QONE_SMOKE_PYTHON:-python3}"
launcher=()
if command -v xvfb-run >/dev/null 2>&1 && [[ -z "${DISPLAY:-}" ]]; then
  launcher=(xvfb-run -a)
fi

# 无 FUSE 的机器（含本机）靠解包运行；解包后跑的仍是同一份 squashfs 内容，
# 能覆盖"sidecar/locale/asat 是否真的被打进产物"这类回归。
APPIMAGE_EXTRACT_AND_RUN=1 "${launcher[@]}" "${python}" scripts/smoke.py --electron "${appimage}"
