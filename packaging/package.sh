#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."
image=ubuntu:22.04
had_image=$(docker images -q "$image")

cleanup() {
    [ -n "$had_image" ] || docker rmi "$image" > /dev/null
}
trap cleanup EXIT

mkdir -p target/packages
docker run --rm --init \
    -e OWNER="$(id -u):$(id -g)" \
    -v "$PWD:/source:ro" \
    -v "$PWD/target/packages:/packages" \
    "$image" /source/packaging/build.sh
ls -lh target/packages
