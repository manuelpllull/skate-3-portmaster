# Skate 3 on the R36S (PortMaster)

The Vita game, built for 64-bit ARM Linux handhelds (RK3326: R36S and its clones; 640x480, 1 GB, Mali-G31).
Same simulation, same game data (`SKATEVITA` packs); a different platform layer.

| Vita | R36S |
|---|---|
| vitaGL + GXM, Cg shaders | GLES2 through the device's driver, GLSL ES shaders (`shaders/gles`, made from the Cg by `tools/cg2gles.py`) |
| `sceCtrl`, touch panels | SDL2 game controller; L1/R1/L3/R3 stand for LB/RB/L3/R3 |
| `sceAudioOut` | SDL2 audio, 48 kHz stereo |
| `ux0:data/SKATEVITA` | `gamedata/SKATEVITA` next to the launcher |
| 960x544 | the same frame stretched over the whole 640x480 panel (fills the screen, no bars) |

SDL2 is not linked: `crates/vita-platform/src/sdl.rs` loads the device's `libSDL2` at run time, so the build needs no
ARM libraries. The code is selected by `target_os = "linux"`; nothing about the Vita build changed.

## Build

```sh
port/r36s/build.sh
```

Needs Docker. It builds `port/r36s/docker/Dockerfile` (Ubuntu 20.04, glibc 2.31, Rust nightly), compiles
`skate-vita` for `aarch64-unknown-linux-gnu` and puts the stripped binary in
`port/r36s/package/skate3/skate3/skate3.aarch64`. Package it with the PortMaster tools (`pm_lint.py`,
`pm_package.py`); the folder `port/r36s/package/skate3` is the submission layout.

## Game data

`port/r36s/data/make-data.sh "<Skate 3 disc image>.iso" "<output folder>"` runs steps 1 to 5 of the repo README in Docker
(Ubuntu 24.04) and leaves `<output folder>/SKATEVITA` (about 1.3 GB): copy it to `ports/skate3/gamedata/`. Working files
(the unpacked disc and the converted data, 20 GB or more) go to `<output folder>/work`, which can be deleted afterwards; a
finished step is not repeated on a re-run. Checked without a disc:
the image builds, the reference project clones at its pinned commit, `extract-xiso`, `vita-bake` and `menu-tables` build,
and every converter script starts. The conversion itself has not been run.

## Status

Compiles and links for aarch64. **Not run on a device yet** (no game data and no device were at hand when it was
written). What is untested and likely to need a first pass on the device:

- window and GLES2 context creation on each CFW (KMSDRM/Mali), the 24-bit depth + 8-bit stencil request;
- S3TC textures: used directly when the driver has `GL_EXT_texture_compression_s3tc`; otherwise decoded on the CPU
  to RGBA8 (up to 8x the memory: the log prints which, once);
- frame time. The Vita ran DownTown with everything on slightly over its budget; the R36S's cores are clocked higher
  but in-order, and the governor decides the clock. Nothing is measured;
- memory: the Vita's budgets (`memory_budget.rs`, 310 MB heap) are kept as they are;
- no touch panels and no stick clicks on the R36S: the bail chord (LT + RT + L3 + R3) needs L3 and R3, which only
  exist on pads that have stick clicks;
- no on-screen keyboard: skater and park names keep their defaults.
