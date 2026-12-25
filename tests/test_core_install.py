"""Install the core through install.sh with a fake desktop and download."""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import zipfile
from pathlib import Path

import pytest

from test_gsettings_strv import _ensure_bin

ROOT = Path(__file__).resolve().parents[1]
EXTENSION_ID = "Fixture@example"
SCHEMA = "schemas/org.gnome.shell.extensions.resource-monitor.gschema.xml"
FILES = {
    "metadata.json": json.dumps(
        {"uuid": EXTENSION_ID, "shell-version": ["45"], "version": 27}
    ),
    "extension.js": """const GPU_MIN_REFRESH_INTERVAL_SECONDS = 5;
      this._refreshTaskRunner = new RefreshTaskRunner();
        if (sensorPathByName.size === 0) {
      this._refreshTime = this._settings.get_int(REFRESH_TIME);
      this._mainTimer = GLib.timeout_add_seconds(
        this._refreshTime,
""",
    "prefs.js": """      this._secondsSpinbutton = this._createSpinButton({
        upper: 60,
        step: 1,
        page: 1,
      });
""",
    "services/settings.js": "indicator._settings.get_int(keys.REFRESH_TIME)\n",
    "services/refreshers.js": "export function refreshCpuValue(indicator) {\n}\n",
    "panel/mainGui.js": """  indicator._cpuValue = _createValueLabel("--");
  addChild(indicator._cpuValue);
""",
    SCHEMA: """<schemalist>
    <schema id="org.gnome.shell.extensions.resource-monitor" path="/fixture/">
        <key name="refreshtime" type="i">
            <default>2</default>
            <range min="1" max="60"/>
        </key>
    </schema>
</schemalist>
""",
}
CORE_SETTINGS = (
    "extensionposition 'right'",
    "displaymode 'primary'",
    "iconsstatus true",
    "itemsposition ['cpu', 'ram', 'stats', 'space', 'wlan', 'gpu', 'eth']",
    "cpustatus true",
    "cpufrequencystatus false",
    "cpuloadaveragestatus false",
    "ramstatus true",
    "ramunit 'numeric'",
    "rammonitor 'used'",
    "swapstatus false",
    "diskstatsstatus false",
    "diskspacestatus true",
    "diskspaceunit 'numeric'",
    "netethstatus true",
    "netunit 'bits'",
    "netunitmeasure 'm'",
    "netwlanstatus false",
    "netautohidestatus true",
    "gpustatus true",
    "gpumemoryunit 'numeric'",
    "gpumemoryunitmeasure 'auto'",
    "gpumemorymonitor 'used'",
    "gpudisplaydevicename false",
    "gpudeviceslist []",
)
STABLE_WIDTHS = (
    "cpuwidth 24",
    "ramwidth 20",
    "diskspacewidth 36",
    "netethwidth 60",
    "gpuwidth 24",
)


def _fake_tools(directory: Path, home: Path) -> None:
    """Write stand-ins for every tool that would reach the desktop or network.

    Parameters: directory - folder placed first on PATH; home - fake target home.
    Returns: None.
    """
    print(f"directory={directory} home={home}")
    scripts = {
        "getent": f'printf "%s:x:1:1::%s:/bin/sh\\n" "$2" "{home}"',
        "curl": 'while [ "$1" != -o ]; do shift; done; cp "$FIXTURE_ZIP" "$2"',
        "gnome-shell": "echo 'GNOME Shell 46.0'",
        "gnome-extensions": "exit 0",
        "nvidia-smi": "exit 0",
        "loginctl": "exit 0",
        "systemctl": "exit 0",
        "dpkg": "exit 0",
        "gsettings": """echo "$*" >> "$GSETTINGS_LOG"
case "$*" in
  *"get org.gnome.shell enabled-extensions") echo "[]" ;;
  "set org.gnome.shell enabled-extensions "*) exit "${ENABLE_STATUS:-0}" ;;
esac""",
    }
    for name, body in scripts.items():
        tool = directory / name
        tool.write_text(f"#!/bin/sh\n{body}\n", encoding="utf-8")
        tool.chmod(0o755)
    print(None)


def _install(
    tmp_path: Path, files: dict[str, str], **overrides: str
) -> tuple[subprocess.CompletedProcess[str], Path, str]:
    """Run a core install of a synthetic extension over an existing one.

    Parameters: tmp_path - scratch directory; files - extension archive contents;
    overrides - extra environment variables.
    Returns: the finished process, extension directory and gsettings calls.
    """
    print(f"tmp_path={tmp_path} files={sorted(files)} overrides={overrides}")
    home, tools, temporary = (tmp_path / name for name in ("home", "tools", "tmp"))
    for directory in (home, tools, temporary):
        directory.mkdir()
    _fake_tools(tools, home)
    archive = tmp_path / "extension.zip"
    with zipfile.ZipFile(archive, "w") as bundle:
        for name, text in files.items():
            bundle.writestr(name, text)
    extension = home / ".local/share/gnome-shell/extensions" / EXTENSION_ID
    extension.mkdir(parents=True)
    (extension / "previous").write_text("working", encoding="utf-8")
    log = tmp_path / "gsettings.log"
    log.touch()
    env = {
        **{key: value for key, value in os.environ.items() if key != "TBM"},
        "PATH": f"{tools}:{os.environ['PATH']}",
        "TMPDIR": str(temporary),
        "FIXTURE_ZIP": str(archive),
        "GSETTINGS_LOG": str(log),
        "TBM_BIN": str(_ensure_bin()),
        "TBM_EXTENSION_ID": EXTENSION_ID,
        "TBM_EXTENSION_URL": "https://example.invalid/fixture.zip",
        "TBM_EXTENSION_SHA256": hashlib.sha256(archive.read_bytes()).hexdigest(),
        "XDG_SESSION_TYPE": "x11",
        **overrides,
    }
    result = subprocess.run(
        ["bash", str(ROOT / "install.sh"), "--select", "rm_refresh_interval"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
        stdin=subprocess.DEVNULL,
        timeout=120,
    )
    print(result.stdout, result.stderr)
    assert not list(temporary.iterdir()), "temporary files must be removed"
    return result, extension, log.read_text(encoding="utf-8")


def test_core_install_publishes_a_patched_extension(tmp_path: Path) -> None:
    """Replace the old tree, patch it, configure it and enable it.

    Parameters: tmp_path - scratch directory. Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    result, extension, calls = _install(tmp_path, FILES, TBM_CPU_TEMP_MARGIN_C="30")
    assert result.returncode == 0, result.stderr
    assert not (extension / "previous").exists()
    assert [path.name for path in extension.parent.iterdir()] == [EXTENSION_ID]
    metadata = json.loads((extension / "metadata.json").read_text(encoding="utf-8"))
    assert metadata["version"] == 9999
    assert metadata["shell-version"] == ["45", "46"]
    module = (extension / "cpuHeat.js").read_text(encoding="utf-8")
    assert "const installedMargin = 30;" in module
    assert (extension / "timerRecovery.js").is_file()
    user_schemas = tmp_path / "home/.local/share/glib-2.0/schemas"
    assert (user_schemas / Path(SCHEMA).name).read_text(encoding="utf-8") == (
        extension / SCHEMA
    ).read_text(encoding="utf-8")
    assert (user_schemas / "gschemas.compiled").is_file()
    prefix = f"--schemadir {extension}/schemas set org.gnome.shell.extensions."
    assert f"{prefix}resource-monitor refreshtime 0.500\n" in calls
    for setting in CORE_SETTINGS:
        assert f"{prefix}resource-monitor {setting}\n" in calls, setting
    for setting in STABLE_WIDTHS:
        assert f"{prefix}resource-monitor {setting}\n" in calls, setting
    enable = f"set org.gnome.shell enabled-extensions ['{EXTENSION_ID}']\n"
    assert enable in calls
    print(None)


@pytest.mark.parametrize(
    "missing", ["extension.js", "prefs.js", "panel/mainGui.js", "metadata.json"]
)
def test_failed_patch_keeps_the_working_extension(tmp_path: Path, missing: str) -> None:
    """Publish nothing when the downloaded release cannot be patched.

    Parameters: tmp_path - scratch directory; missing - file absent from the release.
    Returns: None.
    """
    print(f"tmp_path={tmp_path} missing={missing}")
    files = {name: text for name, text in FILES.items() if name != missing}
    result, extension, calls = _install(tmp_path, files)
    assert result.returncode != 0
    assert (extension / "previous").read_text(encoding="utf-8") == "working"
    assert " set " not in calls and not calls.startswith("set ")
    print(None)


@pytest.mark.parametrize(
    "overrides",
    [{"TBM_EXTENSION_SHA256": "0" * 64}, {"TBM_CPU_TEMP_MARGIN_C": "3;4"}],
)
def test_rejected_input_keeps_the_working_extension(
    tmp_path: Path, overrides: dict[str, str]
) -> None:
    """Refuse a wrong checksum and an invalid margin before publishing.

    Parameters: tmp_path - scratch directory; overrides - rejected environment value.
    Returns: None.
    """
    print(f"tmp_path={tmp_path} overrides={overrides}")
    result, extension, _calls = _install(tmp_path, FILES, **overrides)
    assert result.returncode != 0
    assert (extension / "previous").exists()
    print(None)


def test_install_fails_when_the_extension_cannot_be_enabled(tmp_path: Path) -> None:
    """Report a failed enable instead of claiming success.

    Parameters: tmp_path - scratch directory. Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    result, _extension, _calls = _install(tmp_path, FILES, ENABLE_STATUS="1")
    assert result.returncode != 0
    print(None)


def test_compact_spacing_releases_every_width(tmp_path: Path) -> None:
    """Set every reserved width to zero in compact mode.

    Parameters: tmp_path - scratch directory. Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    result, _extension, calls = _install(tmp_path, FILES, TBM_SPACING_MODE="compact")
    assert result.returncode == 0, result.stderr
    for setting in STABLE_WIDTHS:
        name = setting.split()[0]
        assert f"resource-monitor {name} 0\n" in calls, name
        assert f"resource-monitor {setting}\n" not in calls, setting
    print(None)
