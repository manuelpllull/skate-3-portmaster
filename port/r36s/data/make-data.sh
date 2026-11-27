#!/bin/bash
# Makes the SKATEVITA game data from your own Skate 3 disc image (an Xbox 360 .iso), with Docker.
#   port/r36s/data/make-data.sh "D:/backups/Skate 3.iso" "D:/skate-out"
# The result is OUT/SKATEVITA (about 1.3 GB): copy it to ports/skate3/gamedata/ on the handheld.
# Working files (the unpacked disc and the converted data, 20 GB or more) go to OUT/work: delete it when done.
# A step that finished is not repeated if you run it again.
set -e
[ $# -eq 2 ] || { echo "usage: $0 <skate3.iso> <output folder>"; exit 2; }
cd "$(dirname "$0")/../../.."
ROOT=$(pwd -W 2>/dev/null || pwd)
ISO=$(cd "$(dirname "$1")" && { pwd -W 2>/dev/null || pwd; })/$(basename "$1")
mkdir -p "$2"; OUT=$(cd "$2" && { pwd -W 2>/dev/null || pwd; })
export MSYS_NO_PATHCONV=1
docker build -t skate-data-build port/r36s/data
docker run --rm -v "$ROOT:/work/skate_vita:ro" -v "$ISO:/iso/skate3.iso:ro" -v "$OUT:/out" \
  -v "$OUT/work:/work/game_data" -v skate-data-engine:/work/skate-3-rust-engine -v skate-data-cargo:/cargo-registry \
  -e CARGO_HOME=/cargo-registry -e HOME=/tmp skate-data-build bash /work/skate_vita/port/r36s/data/inner.sh
