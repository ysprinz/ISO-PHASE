#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
target=${ISO_PHASE_TARGET:-"$root/target"}
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
bin="$HOME/.local/bin"
id=io.github.ysprinz.IsoPhase
test -x "$target/debug/ytm-rs" || { echo "Build the debug player first." >&2; exit 1; }
mkdir -p "$bin" "$data/applications" "$data/icons/hicolor/256x256/apps"
ISO_PHASE_TARGET="$target" python3 "$root/linux/iso-phase-live.py" --install-built
# Install before publishing the entry so launchers never cache a missing icon.
icon="$data/icons/hicolor/256x256/apps/$id.png"
for px in 16 20 24 32 40 48 64 96 128 256 512; do
    install -Dm644 "$root/assets/iso-phase/png/$px.png" "$data/icons/hicolor/${px}x${px}/apps/$id.png"
done
install -Dm644 "$root/assets/iso-phase/app.svg" "$data/icons/hicolor/scalable/apps/$id.svg"
if command -v gtk-update-icon-cache >/dev/null; then
    gtk-update-icon-cache -f -t "$data/icons/hicolor" || echo "Icon cache refresh failed" >&2
fi
python3 - "$root" "$target" "$bin/iso-phase" "$data/applications/$id.desktop" "$icon" <<'PY'
from pathlib import Path
import shlex, sys
root, target, path, desktop, icon = sys.argv[1:]
entry = Path(path)
if entry.exists() and "# ISO PHASE live launcher" not in entry.read_text(errors="ignore"):
    sys.exit("A different iso-phase command already exists.")
entry.write_text("#!/bin/sh\n# ISO PHASE live launcher\nexport ISO_PHASE_TARGET=" + shlex.quote(target) +
                 "\nexec python3 " + shlex.quote(root + "/linux/iso-phase-live.py") + ' "$@"\n')
entry.chmod(0o755)
template = Path(root, "linux", Path(desktop).name).read_text()
template = template.replace("Icon=io.github.ysprinz.IsoPhase", "Icon=" + icon)
Path(desktop).write_text(template.replace("Exec=iso-phase", 'Exec="' + path.replace("%","%%") + '"'))
PY
desktop-file-validate "$data/applications/$id.desktop"
# Keep the old command for pinned shortcuts. Retire only our own generated menu entry.
old="$data/applications/io.github.ysprinz.SIGNAL.desktop"
if [ -f "$old" ] && grep -Fxq "Exec=\"$bin/signal-music\"" "$old" && grep -Fq '# SIGNAL live launcher' "$bin/signal-music"; then
    mv -n "$old" "$old.pre-horizon"
fi
update-desktop-database "$data/applications"
