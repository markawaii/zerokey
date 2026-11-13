#!/bin/sh
# Activate rule definitions; reconnecting USB grants the active session access.
if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || :
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database /usr/share/applications || :
fi
