#[cfg(device)]
mod app;
#[cfg(all(device, feature = "replay"))]
mod autoplay;
#[cfg(all(device, feature = "soak"))]
mod soak;
#[cfg(all(device, feature = "stream-bench"))]
mod stream_bench;
#[cfg(device)]
mod lab;
#[cfg(device)]
mod packs;
mod dropper;
#[cfg(device)]
mod parks;
#[cfg(device)]
mod fe_menus;
#[cfg(device)]
mod retail_hud;
mod alloc;
mod audio;
#[cfg(device)]
mod retail_audio;
#[cfg(device)]
mod district_stream;
mod memory_budget;
mod hud;
mod menu;
mod button_icons;
mod replay_camera;
mod session_replay;
mod world_replay;
mod teleporters;
mod teleporter_icons;
#[cfg(device)]
mod called_trails;
#[cfg(device)]
mod colour_grade;
mod settings;
mod career;
mod progression;
mod skaters;
mod cac_preview;
mod cas_look;
mod vita_menus;
mod trick_demo;
mod skin;
#[cfg(feature = "stage-profile")]
mod span_profile;

/// Small blocks are cached per thread: no lock on the hot path (see `alloc.rs`).
#[cfg(target_os = "vita")]
#[global_allocator]
static ALLOC: alloc::Cached = alloc::Cached;

#[cfg(target_os = "vita")]
use vita_newlib_shims as _;

// Memory layout. Stack, newlib heap and sceLibc heap all live in MAIN.
#[cfg(target_os = "vita")]
#[used]
#[unsafe(export_name = "sceUserMainThreadStackSize")]
pub static STACK: u32 = 2 * 1024 * 1024;
#[cfg(target_os = "vita")]
#[used]
#[unsafe(export_name = "_newlib_heap_size_user")]
pub static HEAP: u32 = 310 * 1024 * 1024;
#[cfg(target_os = "vita")]
#[used]
#[unsafe(export_name = "sceLibcHeapSize")]
pub static LIBC: u32 = 8 * 1024 * 1024;

#[cfg(device)]
fn main() {
    // The 3D view of the live simulation, with the input lab one chord away,
    // and the game loop.
    #[cfg(feature = "stage-profile")]
    span_profile::install();
    app::run();
}

#[cfg(not(device))]
fn main() {
    println!(
        "skate vita {}: this binary runs on the PS Vita; build it with `cargo vita build vpk -- --release`",
        env!("CARGO_PKG_VERSION")
    );
}
