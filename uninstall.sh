#!/bin/sh
# Removes the custom version. The original in /usr/bin takes over again.
set -eu
sudo rm -f /usr/local/bin/cosmic-greeter
echo "Removed. The original screens return the next time you log out."
