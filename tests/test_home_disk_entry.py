"""CLI contract tests for the disk entry saved by configure-resource-monitor."""

from __future__ import annotations

import ast
import json
import os
import subprocess
from pathlib import Path

import pytest
from test_gsettings_strv import _ensure_bin

HEADER = "Filesystem 1024-blocks Used Available Capacity Mounted on"
ROOT_ROW = "/dev/sdx1 1000 400 600 40% /"
HOME_ROW = "/dev/sdx2 1000 400 600 40% /home"


def _saved_disks(tmp_path: Path, home_row: str, flag: str) -> list[dict]:
    """Run the helper with fake df and gsettings commands.
    Parameters: tmp_path - scratch directory; home_row - df row that holds /home; flag - display mode option.
    Returns: disk entries passed to gsettings.
    """
    print(f"tmp_path={tmp_path} home_row={home_row} flag={flag}")
    rows = list(dict.fromkeys([ROOT_ROW, home_row]))
    log = tmp_path / "disks"
    scripts = {
        "df": f"""if [ "$#" -gt 1 ]; then printf '%s\\n' '{HEADER}' '{home_row}'; else printf '%s\\n' '{HEADER}' {" ".join(f"'{row}'" for row in rows)}; fi""",
        "gsettings": f"""for last; do :; done; case " $* " in *" diskdeviceslist "*) printf '%s' "$last" > '{log}';; esac""",
    }
    for name, body in scripts.items():
        script = tmp_path / name
        script.write_text(f"#!/bin/sh\n{body}\n", encoding="utf-8")
        script.chmod(0o755)
    subprocess.run(
        [str(_ensure_bin()), "configure-resource-monitor", flag, "--schema-dir", str(tmp_path)],
        check=True,
        env={**os.environ, "PATH": f"{tmp_path}:{os.environ['PATH']}"},
    )
    result = [json.loads(entry) for entry in ast.literal_eval(log.read_text(encoding="utf-8"))]
    print(result)
    return result


@pytest.mark.parametrize("flag", ["--disk-space-gb", "--disk-space-perc-home-only"])
@pytest.mark.parametrize(
    ("home_row", "device", "mount_point"),
    [(ROOT_ROW, "/dev/sdx1", "/"), (HOME_ROW, "/dev/sdx2", "/home")],
)
def test_home_disk_is_saved_with_its_real_mount_point(tmp_path, home_row, device, mount_point, flag):
    """The preferences window drops entries whose mount point does not exist.
    Parameters: tmp_path - scratch directory; home_row - df row; device, mount_point - expected values; flag - option.
    Returns: None.
    """
    print(f"tmp_path={tmp_path} home_row={home_row} device={device} mount_point={mount_point} flag={flag}")
    disks = _saved_disks(tmp_path, home_row, flag)
    assert [(d["device"], d["mountPoint"], d["displayName"], d["space"]) for d in disks] == [
        (device, mount_point, "/home", True)
    ]
    print("None")
