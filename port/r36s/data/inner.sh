#!/bin/bash
# Runs inside the container: steps 1 to 5 of the repo README ("Making your own game data"), then copies the result
# to /out. Each finished step leaves a marker in the data volume, so a re-run continues where it stopped.
set -euo pipefail
cd /work/skate_vita
export CARGO_TARGET_DIR=/cargo-registry/target
mkdir -p ../game_data
G=../game_data
marker() { echo "$G/.done-$1"; }
need() { [ ! -f "$(marker $1)" ] && echo "== step $1" ; }

# Step 1: the reference project, at the commit this port is built against.
if [ ! -d ../skate-3-rust-engine ]; then
  git clone -q https://github.com/SK8-ENGINE/skate-3-rust-engine ../skate-3-rust-engine
  git -C ../skate-3-rust-engine fetch -q origin pull/52/head
  git -C ../skate-3-rust-engine checkout -q 3d14a7bb
fi

# Step 2: unpack the disc image.
if need extract; then
  [ -d $G/tools/extract-xiso ] || git clone -q https://github.com/XboxDev/extract-xiso $G/tools/extract-xiso
  cmake -S $G/tools/extract-xiso -B $G/tools/extract-xiso/build >/dev/null
  cmake --build $G/tools/extract-xiso/build >/dev/null
  # A raw Xbox 360 dump (7.8 GB) holds the game filesystem at an offset (XGD1 0x18300000, XGD2 0xFD90000, XGD3
  # 0x2080000); extract-xiso only reads one that starts at 0, so cut it out first, found by its signature.
  OFF=$(python3 -c "
f = open('/iso/skate3.iso', 'rb')
for base in (0, 0xFD90000, 0x2080000, 0x18300000):
    f.seek(base + 0x10000)
    if f.read(20) == b'MICROSOFT*XBOX*MEDIA':
        print(base)
        break
")
  [ -n "$OFF" ] || { echo "no Xbox 360 game filesystem found in the disc image"; exit 1; }
  IMG=/iso/skate3.iso
  if [ "$OFF" != "0" ]; then
    echo "game filesystem at offset $OFF: cutting it out"
    dd if=/iso/skate3.iso of=$G/skate3.xiso bs=4M iflag=skip_bytes skip=$OFF status=none
    IMG=$G/skate3.xiso
  fi
  mkdir -p $G/skate3_x360
  $G/tools/extract-xiso/build/extract-xiso -x $IMG -d $G/skate3_x360
  rm -f $G/skate3.xiso
  [ -f $G/skate3_x360/default.xex ] || { echo "no default.xex after extracting: not an Xbox 360 disc image?"; exit 1; }
  touch "$(marker extract)"
fi

# Step 3: convert the disc into Vita-ready data.
V=$G/prepared/tools/vgmstream-cli
if need prepare; then
  mkdir -p $V
  curl -sL -o $V/linux.zip https://github.com/vgmstream/vgmstream/releases/download/r2117/vgmstream-linux.zip
  unzip -qo $V/linux.zip -d $V && mv -f $V/vgmstream-cli $V/vgmstream-cli.exe && chmod +x $V/vgmstream-cli.exe && touch $V/.complete
  python3 ../skate-3-rust-engine/tools/prepare_assets.py --game-root $G/skate3_x360 --output $G/prepared --game-exe /bin/true
  touch "$(marker prepare)"
fi
INSTALL=$G/prepared/$(python3 -c "import json; print(json.load(open('$G/prepared/installation.json'))['directory'])")
if need menutables; then
  cargo run --release --manifest-path tools/menu-tables/Cargo.toml -- $G/skate3_x360/default.xex $INSTALL/assets/private/menu-tables.json
  touch "$(marker menutables)"
fi

# Step 4: the menu screens, the object catalogue and the character customisation data.
if need screens; then
  python3 tools/prepare_menu_screens.py --game $G/skate3_x360 --assets $INSTALL/assets --work $G/menu-movies-work
  C=$INSTALL/assets/private/stock/skater-collections.json
  for s in hud2/manualmeter hud2/trickanalyser hud2/hudminimap; do
    python3 tools/prepare_ui_screen.py --game $G/skate3_x360 --collections $C --output $G/ui-screens --bundle data/fe/source/screens/$s
    python3 tools/link_ui_screen.py --game $G/skate3_x360 --collections $C --output $G/ui-screens --screen ${s##*/}
  done
  python3 tools/prepare_object_catalog.py --game $G/skate3_x360 --assets $INSTALL/assets
  (cd ../skate-3-rust-engine && python3 -m tools.asset_pipeline.customiser_setup --game ../game_data/skate3_x360 --assets "$INSTALL/assets")
  python3 tools/cas_set.py --game $G/skate3_x360 --assets $INSTALL/assets
  python3 tools/cas_thumbs.py --game $G/skate3_x360 --assets $INSTALL/assets
  python3 tools/cas_stamps.py --game $G/skate3_x360 --assets $INSTALL/assets
  touch "$(marker screens)"
fi

# Step 5: bake the packs.
if need bake; then
  cargo build --release -p vita-bake
  OUT=$G/SKATEVITA
  B=$CARGO_TARGET_DIR/release/vita-bake
  $B sim      $INSTALL/assets $OUT
  $B skater   $INSTALL/assets/private/skater.glb $OUT
  $B ui       $INSTALL/assets $OUT $G/ui-screens
  $B maps     $INSTALL $OUT
  $B district $INSTALL $OUT
  $B props    $INSTALL $OUT
  $B living   $INSTALL $OUT
  $B audio    $INSTALL/assets/private/audio $OUT
  $B ambience $INSTALL/assets/private/audio $OUT
  $B trickguide $INSTALL $OUT
  $B catalog  $INSTALL $OUT
  $B cas      $INSTALL $OUT
  touch "$(marker bake)"
fi

# Step 6: out to the host folder.
rm -rf /out/SKATEVITA && cp -r $G/SKATEVITA /out/SKATEVITA
ls -lh /out/SKATEVITA | head -30
du -sh /out/SKATEVITA
