#!/bin/sh
# Installs openatk for all users of this computer. With --uninstall it removes the same files.
set -eu

# Some versions of `install` give the folders they make the caller's umask. All users need them.
umask 022

program=/usr/local/bin/openatk
desktop_entry=/usr/local/share/applications/app.openatk.desktop
icon=/usr/local/share/icons/hicolor/256x256/apps/app.openatk.png
licences=/usr/local/share/licenses/openatk
rule=/etc/udev/rules.d/70-openatk.rules

# Where udev does not run, as in a container, nobody listens: it reads the rules when it starts.
udev_runs() {
  [ -S /run/udev/control ]
}

require_files() {
  for file in "$@"; do
    if [ ! -f "$file" ]; then
      echo "The archive is incomplete, \"$file\" is missing. Nothing was changed." >&2
      exit 1
    fi
  done
}

install_files() {
  cd "$(dirname "$(readlink -f "$0")")"
  require_files openatk app.openatk.desktop app.openatk.png 70-openatk.rules \
    LICENSE "IBM Plex Sans LICENSE.txt" "THIRD-PARTY LICENSES.txt"

  install -D -m 755 openatk "$program"
  install -D -m 644 app.openatk.desktop "$desktop_entry"
  install -D -m 644 app.openatk.png "$icon"
  install -D -m 644 -t "$licences" \
    LICENSE "IBM Plex Sans LICENSE.txt" "THIRD-PARTY LICENSES.txt"
  install -D -m 644 70-openatk.rules "$rule"

  # The files are in place, so a failure of udev is reported and is not one of the installation.
  if udev_runs; then
    if ! udevadm control --reload; then
      echo "openatk: udev did not load the rule for the mouse, restart the computer to use it." >&2
    # "add" and not "change", because a running openatk looks for the mouse only on "add".
    elif ! udevadm trigger --subsystem-match=hidraw --action=add; then
      echo "openatk: udev did not apply the rule to a connected mouse, replug the mouse." >&2
    fi
  fi
}

uninstall_files() {
  rm -rf "$program" "$desktop_entry" "$icon" "$licences" "$rule"

  if udev_runs && ! udevadm control --reload; then
    echo "openatk: udev did not reload its rules, restart the computer to apply the change." >&2
  fi
}

case "$#:${1-}" in
  0:) action=install_files ;;
  1:--uninstall) action=uninstall_files ;;
  *)
    echo "Usage: install.sh [--uninstall]" >&2
    exit 2
    ;;
esac

if [ "$(id -u)" -ne 0 ]; then
  echo "install.sh must run as root, for example with sudo. Nothing was changed." >&2
  exit 1
fi

"$action"
