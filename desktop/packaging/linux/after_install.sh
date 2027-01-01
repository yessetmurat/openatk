#!/bin/sh
# Applies the udev rule to a mouse that is plugged in already.
#
# A failure is reported and does not fail the installation: the files are in place, and a package
# whose script fails can neither be repaired nor removed.
set -eu

# Where udev does not run, as in a container, nobody listens: it reads the rules when it starts.
if [ -S /run/udev/control ]; then
  if ! udevadm control --reload; then
    echo "openatk: udev did not load the rule for the mouse, restart the computer to use it." >&2
  # "add" and not "change", because a running openatk looks for the mouse only on "add".
  elif ! udevadm trigger --subsystem-match=hidraw --action=add; then
    echo "openatk: udev did not apply the rule to a connected mouse, replug the mouse." >&2
  fi
fi
