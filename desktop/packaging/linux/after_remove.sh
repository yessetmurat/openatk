#!/bin/sh
# Makes udev forget the removed rule. An upgrade runs this too, when the new rule is in place.
#
# A failure is reported and does not fail the removal: the files are gone, and a package whose
# script fails can neither be repaired nor removed.
set -eu

# Where udev does not run, as in a container, nobody listens: it reads the rules when it starts.
if [ -S /run/udev/control ]; then
  if ! udevadm control --reload; then
    echo "openatk: udev did not reload its rules, restart the computer to apply the change." >&2
  fi
fi
