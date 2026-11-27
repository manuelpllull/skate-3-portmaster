//! skate vita platform layer. Everything that touches the Vita's
//! system libraries lives here (and in `vita-render` / `skate-vita`), so `skate-core`
//! and `skate-sim` stay platform-agnostic.
//!
//! - [`controls`]: the Xbox 360 → Vita mapping, as a pure function from pad and
//!   touch samples to the reference's `XboxState`. It builds and is tested on the
//!   desktop.
//! - [`vita`] (Vita only): pad/touch polling, power clocks, thread placement, idle
//!   timers and the data root.
//! - [`ime`] (Vita only): the system keyboard.
//!
//! The R36S / PortMaster build (`target_os = "linux"`, aarch64) swaps in `linux.rs`, `ime_linux.rs` and
//! `sdl.rs` under the same module names, so the game's call sites are the same on both.
pub mod controls;

#[cfg(target_os = "vita")]
pub mod ime;
#[cfg(target_os = "vita")]
pub mod vita;

#[cfg(target_os = "linux")]
#[path = "ime_linux.rs"]
pub mod ime;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
pub mod vita;
#[cfg(target_os = "linux")]
pub mod sdl;

/// The data root as a string literal (so it can sit in `concat!`): the memory card on the Vita; `gamedata/SKATEVITA`
/// beside the launcher's working directory on the R36S (PortMaster's `gamedata` folder: saves and settings land
/// there too).
#[cfg(target_os = "vita")]
#[macro_export]
macro_rules! data_root {
    () => {
        "ux0:data/SKATEVITA"
    };
}
#[cfg(not(target_os = "vita"))]
#[macro_export]
macro_rules! data_root {
    () => {
        "gamedata/SKATEVITA"
    };
}

/// Data root on the memory card. Assets live in `assets/`, settings in the root.
pub const DATA_ROOT: &str = data_root!();
