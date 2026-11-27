//! skate vita renderer on vitaGL. vitaGL owns the display; there is
//! no SDL. The pure parts (projection, the Course mesh) build and are tested on the
//! desktop; the GL parts are Vita-only.
/// A shader's source as a NUL-terminated string: the Vita's Cg (`shaders/<name>.cg`) or the R36S's GLSL ES
/// (`shaders/gles/<name>.glsl`, made from the Cg by `tools/cg2gles.py`). Every file that uses it sits in `src/`.
#[cfg(target_os = "vita")]
macro_rules! shader {
    ($name:literal) => {
        concat!(include_str!(concat!("../../../shaders/", $name, ".cg")), "\0")
    };
}
#[cfg(target_os = "linux")]
macro_rules! shader {
    ($name:literal) => {
        concat!(include_str!(concat!("../../../shaders/gles/", $name, ".glsl")), "\0")
    };
}

pub mod course;
pub mod math;
pub mod spans;
#[cfg(device)]
pub mod apt;
#[cfg(device)]
pub mod district;
#[cfg(device)]
mod gl;
#[cfg(device)]
pub mod scene;
#[cfg(device)]
pub mod ui;
#[cfg(device)]
pub mod vgl;

/// MAIN memory vitaGL leaves free for everything else. 16 MiB left 10-14 MiB that nothing took (kernel's free size in
/// DownTown, loading and playing): 6 went to the heap, which leaves 4-8.
#[cfg(device)]
const RAM_THRESHOLD: i32 = 10 * 1024 * 1024;

/// Initializes vitaGL (960 × 544, no MSAA, vsync on). Call once before anything else.
#[cfg(device)]
pub fn init() {
    use vgl::*;
    unsafe {
        // Not a success flag: GL_TRUE means a smaller framebuffer than requested.
        if vglInitExtended(0, math::WIDTH, math::HEIGHT, RAM_THRESHOLD, SCE_GXM_MULTISAMPLE_NONE) != GL_FALSE {
            println!("vglInitExtended: fell back to a smaller framebuffer than {}x{}", math::WIDTH, math::HEIGHT);
        }
        vglWaitVblankStart(GL_TRUE);
        glViewport(0, 0, math::WIDTH, math::HEIGHT);
    }
}

/// Shows the frame (waits for vblank); `dialog`: a system dialog (the keyboard) runs and draws over it.
/// The 3D passes draw over the whole screen (the R36S's panel); on the Vita that is the frame itself.
#[cfg(device)]
pub fn scene_viewport() {
    #[cfg(target_os = "linux")]
    unsafe { vgl::set_scene_viewport() };
    #[cfg(target_os = "vita")]
    unsafe { vgl::glViewport(0, 0, math::WIDTH, math::HEIGHT) };
}

/// The HUD and menus draw in the game's frame, in its proportions.
#[cfg(device)]
pub fn ui_viewport() {
    #[cfg(target_os = "linux")]
    unsafe { vgl::set_ui_viewport() };
    #[cfg(target_os = "vita")]
    unsafe { vgl::glViewport(0, 0, math::WIDTH, math::HEIGHT) };
}

#[cfg(device)]
pub fn swap(dialog: bool) {
    #[cfg(target_os = "linux")]
    debug_screenshot();
    unsafe { vgl::vglSwapBuffers(if dialog { vgl::GL_TRUE } else { vgl::GL_FALSE }) };
}

/// Reads the frame into `rgba` (`WIDTH` x `HEIGHT` x 4, bottom row first). The Vita draws it at that size.
#[cfg(target_os = "vita")]
fn read_frame(rgba: &mut [u8]) {
    use vgl::*;
    unsafe { glReadPixels(0, 0, math::WIDTH, math::HEIGHT, GL_RGBA, GL_UNSIGNED_BYTE, rgba.as_mut_ptr().cast()) };
}

/// The R36S draws the frame smaller than `WIDTH` x `HEIGHT`, in the middle of the panel (`vgl_gles.rs`): read that
/// rectangle and stretch it back to the game's size, so screenshots and photos keep theirs.
#[cfg(target_os = "linux")]
fn read_frame(rgba: &mut [u8]) {
    use vgl::*;
    let (x, y, fw, fh) = frame_rect();
    let mut raw = vec![0u8; (fw * fh * 4) as usize];
    unsafe { glReadPixels(x, y, fw, fh, GL_RGBA, GL_UNSIGNED_BYTE, raw.as_mut_ptr().cast()) };
    let (w, h) = (math::WIDTH as usize, math::HEIGHT as usize);
    for dy in 0..h {
        let sy = dy * fh as usize / h;
        for dx in 0..w {
            let sx = dx * fw as usize / w;
            rgba[(dy * w + dx) * 4..][..4].copy_from_slice(&raw[(sy * fw as usize + sx) * 4..][..4]);
        }
    }
}

#[cfg(device)]
/// The frame buffer as RGBA8, opaque (alpha 255), bottom row first (GL's order): `WIDTH` x `HEIGHT`, into `rgba`, which
/// keeps its capacity. False when it has too little and the heap has no block that large: the callers can go without,
/// and aborting is not worth a picture.
pub fn read_rgba(rgba: &mut Vec<u8>) -> bool {
    use vgl::*;
    let (w, h) = (math::WIDTH as usize, math::HEIGHT as usize);
    rgba.clear();
    if rgba.try_reserve_exact(w * h * 4).is_err() {
        return false;
    }
    rgba.resize(w * h * 4, 0u8);
    read_frame(rgba);
    for px in rgba.chunks_exact_mut(4) {
        px[3] = 255;
    }
    true
}

/// The size of the picture the game draws into, in pixels: the game's own on the Vita, the whole panel on the R36S.
#[cfg(device)]
pub fn screen_size() -> (u32, u32) {
    #[cfg(target_os = "linux")]
    {
        let (w, h) = vgl::window_size();
        (w as u32, h as u32)
    }
    #[cfg(target_os = "vita")]
    {
        (math::WIDTH as u32, math::HEIGHT as u32)
    }
}

/// Reads the whole picture (`screen_size`) into `rgba`, opaque, bottom row first. None when the heap has no room.
#[cfg(device)]
pub fn read_screen(rgba: &mut Vec<u8>) -> Option<(u32, u32)> {
    use vgl::*;
    let (w, h) = screen_size();
    let n = w as usize * h as usize * 4;
    rgba.clear();
    if rgba.try_reserve_exact(n).is_err() {
        return None;
    }
    rgba.resize(n, 0u8);
    unsafe { glReadPixels(0, 0, w as GLsizei, h as GLsizei, GL_RGBA, GL_UNSIGNED_BYTE, rgba.as_mut_ptr().cast()) };
    for px in rgba.chunks_exact_mut(4) {
        px[3] = 255;
    }
    Some((w, h))
}

#[cfg(device)]
/// The frame buffer as a 24-bit BMP (what is on screen after the last draw, 960 x 544). Rows are
/// kept in the order GL returns them (bottom row first), which is a BMP's own order.
pub fn screenshot_bmp() -> Vec<u8> {
    // The whole picture: on the R36S that is the panel, with the world in the bars too.
    let (w, h) = screen_size();
    let (w, h) = (w as usize, h as usize);
    let mut rgba = Vec::new();
    if read_screen(&mut rgba).is_none() {
        return Vec::new();
    }
    let row = (w * 3 + 3) & !3;
    let size = 54 + row * h;
    let mut out = Vec::with_capacity(size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(size as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in 0..h {
        let line = &rgba[y * w * 4..(y + 1) * w * 4];
        for px in line.chunks_exact(4) {
            out.extend_from_slice(&[px[2], px[1], px[0]]);
        }
        out.resize(54 + (y + 1) * row, 0);
    }
    out
}

/// R36S debugging: `SKATE_SCREENSHOT=<seconds>:<path>` saves the first frame drawn `seconds` after the first one (as
/// drawn, before the swap) to `path` as a BMP, so a device run can bring a picture back without the replay editor.
#[cfg(target_os = "linux")]
fn debug_screenshot() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static PLAN: std::sync::OnceLock<Option<(f32, String)>> = std::sync::OnceLock::new();
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static DONE: AtomicBool = AtomicBool::new(false);
    let plan = PLAN.get_or_init(|| {
        let value = std::env::var("SKATE_SCREENSHOT").ok()?;
        let (seconds, path) = value.split_once(':')?;
        Some((seconds.parse().ok()?, path.to_string()))
    });
    let start = START.get_or_init(std::time::Instant::now);
    if let Some((seconds, path)) = plan {
        if start.elapsed().as_secs_f32() >= *seconds && !DONE.swap(true, Ordering::Relaxed) {
            println!("screenshot: reading the frame");
            let started = std::time::Instant::now();
            let bmp = screenshot_bmp();
            println!("screenshot: read {} bytes in {} ms", bmp.len(), started.elapsed().as_millis());
            match std::fs::write(path, bmp) {
                Ok(()) => println!("screenshot saved to {path}"),
                Err(e) => println!("screenshot to {path}: {e}"),
            }
        }
    }
}
