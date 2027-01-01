#!/bin/bash
# Makes the Linux packages from target/release/openatk and from the licences of its crates, which
# cargo-about collected into "target/THIRD-PARTY LICENSES.txt" (see the README):
#   target/package/openatk-<version>-linux-x64.{deb,rpm,tar.gz}
#
# Usage: OPENATK_MAINTAINER="Name <address>" package.sh <x.y.z>
#
# The maintainer is published in the .deb and the .rpm. Needs nfpm in PATH and GNU tar.
# OPENATK_ARCH is for tests on another computer, for example arm64.
set -eu

if [[ $# -ne 1 || ! $1 =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Usage: package.sh <x.y.z>" >&2
  exit 2
fi
: "${OPENATK_MAINTAINER:?set it to \"Name <address>\", the packages publish it}"

export OPENATK_MAINTAINER
export OPENATK_VERSION=$1
export OPENATK_ARCH=${OPENATK_ARCH:-amd64}

cd "$(dirname "$0")/../../.."
name=openatk-$OPENATK_VERSION-linux-${OPENATK_ARCH/#amd64/x64}
output=target/package
mkdir -p "$output"

for format in deb rpm; do
  nfpm package --config desktop/packaging/linux/nfpm.yaml \
    --packager "$format" --target "$output/$name.$format"
done

staging=$(mktemp -d)
trap 'rm -rf "$staging"' EXIT
folder=$staging/$name
install -d -m 755 "$folder"
install -m 755 target/release/openatk desktop/packaging/linux/install.sh "$folder"
install -m 644 LICENSE desktop/packaging/linux/{app.openatk.desktop,70-openatk.rules} "$folder"
install -m 644 desktop/assets/app.png "$folder/app.openatk.png"
install -m 644 desktop/assets/fonts/OFL.txt "$folder/IBM Plex Sans LICENSE.txt"
install -m 644 "target/THIRD-PARTY LICENSES.txt" "$folder"

# The archive does not name the user who made it.
tar --create --gzip --owner=0 --group=0 --numeric-owner \
  --file "$output/$name.tar.gz" --directory "$staging" "$name"
