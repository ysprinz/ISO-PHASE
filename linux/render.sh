#!/bin/sh
# Apply graphics overrides only to the player, never to the build or desktop.
set -eu
mode=${ISO_PHASE_GPU:-${SIGNAL_GPU:-}}
config=${XDG_CONFIG_HOME:-"$HOME/.config"}/iso-phase/renderer
if [ -z "$mode" ] && [ -f "$config" ] && [ -r "$config" ]; then
    IFS= read -r mode < "$config" || :
fi

vendors=/usr/share/glvnd/egl_vendor.d
case "${mode:-software}" in
    nvidia)
        if [ -r /dev/nvidiactl ] && [ -w /dev/nvidiactl ] &&
           [ -r "$vendors/10_nvidia.json" ] && [ -c /dev/nvidia0 ]; then
            unset LIBGL_ALWAYS_SOFTWARE MESA_LOADER_DRIVER_OVERRIDE DRI_PRIME
            export __NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia
            export __EGL_VENDOR_LIBRARY_FILENAMES="$vendors/10_nvidia.json"
            exec "$@"
        fi
        echo "ISO PHASE: NVIDIA device or EGL driver unavailable, using Mesa software rendering." >&2
        ;;
    1|system) exec "$@" ;;
    0|software) ;;
    *) echo "ISO PHASE: unknown renderer, using software rendering." >&2 ;;
esac

unset __NV_PRIME_RENDER_OFFLOAD __NV_PRIME_RENDER_OFFLOAD_PROVIDER DRI_PRIME
export LIBGL_ALWAYS_SOFTWARE=1 __GLX_VENDOR_LIBRARY_NAME=mesa
if [ -r "$vendors/50_mesa.json" ]; then
    export __EGL_VENDOR_LIBRARY_FILENAMES="$vendors/50_mesa.json"
fi
exec "$@"
