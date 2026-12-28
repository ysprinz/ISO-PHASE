#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
target=${SIGNAL_TARGET:-"$root/target"}
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
bin="$HOME/.local/bin"
id=io.github.ysprinz.SIGNAL
test -x "$target/debug/ytm-rs" || { echo "Build the debug player first." >&2; exit 1; }
mkdir -p "$bin" "$data/applications" "$data/icons/hicolor/256x256/apps"
SIGNAL_TARGET="$target" python3 "$root/linux/signal-live.py" --install-built
python3 - "$root" "$target" "$bin/signal-music" "$data/applications/$id.desktop" <<'PY'
from pathlib import Path
import shlex, sys
root, target, path, desktop = sys.argv[1:]
entry = Path(path)
if entry.exists() and "# SIGNAL live launcher" not in entry.read_text(errors="ignore"):
    sys.exit("A different signal-music command already exists.")
entry.write_text("#!/bin/sh\n# SIGNAL live launcher\nexport SIGNAL_TARGET=" + shlex.quote(target) +
                 "\nexec python3 " + shlex.quote(root + "/linux/signal-live.py") + "\n")
entry.chmod(0o755)
template = Path(root, "linux", Path(desktop).name).read_text()
Path(desktop).write_text(template.replace("Exec=signal-music", 'Exec="' + path.replace("%","%%") + '"'))
PY
magick "$root/assets/icon/signal.png" -resize 256x256 -strip "PNG32:$data/icons/hicolor/256x256/apps/$id.png"
desktop-file-validate "$data/applications/$id.desktop"
update-desktop-database "$data/applications"
