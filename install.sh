#!/bin/sh
# Installs next to the original, never over it: /usr/local/bin is searched before /usr/bin.
set -eu
cd "$(dirname "$0")"
new=out/cosmic-greeter
pin=$(cut -c1-7 UPSTREAM)

[ -x "$new" ] || { echo "Run ./build.sh first." >&2; exit 1; }
[ -x /usr/bin/cosmic-greeter ] || { echo "The original /usr/bin/cosmic-greeter is missing, so there would be nothing to fall back to. Stopping." >&2; exit 1; }
"$new" --version >/dev/null || { echo "The new build does not start. Stopping." >&2; exit 1; }

have=$(dpkg-query -W -f '${Version}' cosmic-greeter 2>/dev/null || echo unknown)
case "$have" in
    *"$pin"*) ;;
    *) [ "${FORCE:-}" = 1 ] || {
        echo "This patch was made for cosmic-greeter $pin, but you have: $have" >&2
        echo "It may not work. To install anyway: FORCE=1 ./install.sh" >&2
        exit 1
    } ;;
esac

sudo install -Dm755 "$new" /usr/local/bin/cosmic-greeter
echo "Installed. Log out to see the new login screen; the lock screen changes after you log back in."
echo "To undo: ./uninstall.sh   (or: sudo rm /usr/local/bin/cosmic-greeter)"
