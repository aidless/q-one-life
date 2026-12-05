"""2026-12-04 五问边界：data-dir 不可用时必须是结构化错误，不是裸 traceback。"""
import io
import json
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "src"))

from qone_life import sidecar  # noqa: E402


def test_data_dir_pointing_at_a_file_returns_structured_error(capsys):
    with tempfile.TemporaryDirectory() as d:
        blocker = Path(d) / "not-a-dir"
        blocker.write_text("x", encoding="utf-8")
        old_stdin = sys.stdin
        sys.stdin = io.StringIO("")
        try:
            rc = sidecar.main(["--data-dir", str(blocker)])
        finally:
            sys.stdin = old_stdin
    out = capsys.readouterr().out
    event = json.loads(out.strip().splitlines()[-1])
    assert rc == 2
    assert event["event"] == "error"
    assert event["code"] == "DATA_DIR_UNUSABLE"
