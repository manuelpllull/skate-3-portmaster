//! SDL2, loaded at run time (the R36S / PortMaster build). PortMaster supplies its own libSDL2, so the
//! binary links nothing from it: `dlopen` finds `libSDL2-2.0.so.0` on the device and the few functions this
//! game needs are looked up by name. Nothing here runs on the Vita.
//!
//! The constants below are SDL 2.0's (`SDL.h`, `SDL_video.h`, `SDL_gamecontroller.h`, `SDL_audio.h`).
#![allow(non_snake_case, non_camel_case_types)]

use core::ffi::{c_char, c_int, c_void, CStr};
use std::sync::OnceLock;

#[link(name = "dl")]
unsafe extern "C" {
    fn dlopen(file: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}
const RTLD_NOW: c_int = 2;
const RTLD_GLOBAL: c_int = 0x100;

pub const SDL_INIT_AUDIO: u32 = 0x10;
pub const SDL_INIT_VIDEO: u32 = 0x20;
pub const SDL_INIT_JOYSTICK: u32 = 0x200;
pub const SDL_INIT_GAMECONTROLLER: u32 = 0x2000;

pub const SDL_WINDOW_FULLSCREEN_DESKTOP: u32 = 0x1001;
pub const SDL_WINDOW_OPENGL: u32 = 0x2;
pub const SDL_WINDOW_SHOWN: u32 = 0x4;
pub const SDL_WINDOWPOS_UNDEFINED: c_int = 0x1FFF_0000;

pub mod gl_attr {
    pub const RED_SIZE: i32 = 0;
    pub const GREEN_SIZE: i32 = 1;
    pub const BLUE_SIZE: i32 = 2;
    pub const ALPHA_SIZE: i32 = 3;
    pub const DOUBLEBUFFER: i32 = 5;
    pub const DEPTH_SIZE: i32 = 6;
    pub const STENCIL_SIZE: i32 = 7;
    pub const CONTEXT_MAJOR_VERSION: i32 = 17;
    pub const CONTEXT_MINOR_VERSION: i32 = 18;
    pub const CONTEXT_PROFILE_MASK: i32 = 21;
    pub const PROFILE_ES: i32 = 4;
}

/// `SDL_GameControllerButton`
pub mod button {
    pub const A: i32 = 0;
    pub const B: i32 = 1;
    pub const X: i32 = 2;
    pub const Y: i32 = 3;
    pub const BACK: i32 = 4;
    pub const GUIDE: i32 = 5;
    pub const START: i32 = 6;
    pub const LEFTSTICK: i32 = 7;
    pub const RIGHTSTICK: i32 = 8;
    pub const LEFTSHOULDER: i32 = 9;
    pub const RIGHTSHOULDER: i32 = 10;
    pub const DPAD_UP: i32 = 11;
    pub const DPAD_DOWN: i32 = 12;
    pub const DPAD_LEFT: i32 = 13;
    pub const DPAD_RIGHT: i32 = 14;
}
/// `SDL_GameControllerAxis`
pub mod axis {
    pub const LEFTX: i32 = 0;
    pub const LEFTY: i32 = 1;
    pub const RIGHTX: i32 = 2;
    pub const RIGHTY: i32 = 3;
    pub const TRIGGERLEFT: i32 = 4;
    pub const TRIGGERRIGHT: i32 = 5;
}

pub const AUDIO_S16SYS: u16 = 0x8010;

#[repr(C)]
pub struct AudioSpec {
    pub freq: c_int,
    pub format: u16,
    pub channels: u8,
    pub silence: u8,
    pub samples: u16,
    pub padding: u16,
    pub size: u32,
    pub callback: Option<unsafe extern "C" fn(*mut c_void, *mut u8, c_int)>,
    pub userdata: *mut c_void,
}

macro_rules! sdl_functions {
    ($( fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?; )*) => {
        /// The resolved SDL entry points.
        pub struct Sdl {
            $( pub $name: unsafe extern "C" fn($($ty),*) $(-> $ret)?, )*
        }
        impl Sdl {
            fn load(handle: *mut c_void) -> Result<Self, String> {
                Ok(Self { $( $name: unsafe {
                    let p = dlsym(handle, concat!(stringify!($name), "\0").as_ptr().cast());
                    if p.is_null() {
                        return Err(format!("{} not found in libSDL2", stringify!($name)));
                    }
                    core::mem::transmute::<*mut c_void, unsafe extern "C" fn($($ty),*) $(-> $ret)?>(p)
                }, )* })
            }
        }
    };
}

sdl_functions! {
    fn SDL_Init(flags: u32) -> c_int;
    fn SDL_InitSubSystem(flags: u32) -> c_int;
    fn SDL_GetError() -> *const c_char;
    fn SDL_GL_SetAttribute(attr: c_int, value: c_int) -> c_int;
    fn SDL_CreateWindow(title: *const c_char, x: c_int, y: c_int, w: c_int, h: c_int, flags: u32) -> *mut c_void;
    fn SDL_GL_CreateContext(window: *mut c_void) -> *mut c_void;
    fn SDL_GL_SetSwapInterval(interval: c_int) -> c_int;
    fn SDL_GL_SwapWindow(window: *mut c_void);
    fn SDL_GL_GetProcAddress(name: *const c_char) -> *mut c_void;
    fn SDL_GL_GetDrawableSize(window: *mut c_void, w: *mut c_int, h: *mut c_int);
    fn SDL_ShowCursor(toggle: c_int) -> c_int;
    fn SDL_PumpEvents();
    fn SDL_FlushEvents(min: u32, max: u32);
    fn SDL_NumJoysticks() -> c_int;
    fn SDL_IsGameController(index: c_int) -> c_int;
    fn SDL_GameControllerOpen(index: c_int) -> *mut c_void;
    fn SDL_GameControllerUpdate();
    fn SDL_GameControllerGetButton(controller: *mut c_void, button: c_int) -> u8;
    fn SDL_GameControllerGetAxis(controller: *mut c_void, axis: c_int) -> i16;
    fn SDL_OpenAudioDevice(device: *const c_char, capture: c_int, desired: *const AudioSpec, obtained: *mut AudioSpec, allowed_changes: c_int) -> u32;
    fn SDL_PauseAudioDevice(device: u32, pause_on: c_int);
}

static SDL: OnceLock<Result<Sdl, String>> = OnceLock::new();

/// The library, loaded on first use. `Err` is the reason it could not be (shown in the log).
pub fn sdl() -> Result<&'static Sdl, &'static str> {
    SDL.get_or_init(|| {
        for name in [c"libSDL2-2.0.so.0", c"libSDL2.so", c"libSDL2-2.0.so"] {
            let handle = unsafe { dlopen(name.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
            if !handle.is_null() {
                return Sdl::load(handle);
            }
        }
        let why = unsafe { dlerror() };
        let why = if why.is_null() { "unknown".into() } else { unsafe { CStr::from_ptr(why) }.to_string_lossy().into_owned() };
        Err(format!("libSDL2 not found: {why}"))
    })
    .as_ref()
    .map_err(String::as_str)
}

pub fn error() -> String {
    match sdl() {
        Ok(s) => unsafe { CStr::from_ptr((s.SDL_GetError)()) }.to_string_lossy().into_owned(),
        Err(e) => e.to_string(),
    }
}

/// The window and its GLES2 context (one per process).
pub struct Window {
    pub handle: *mut c_void,
    pub width: i32,
    pub height: i32,
}
unsafe impl Send for Window {}
unsafe impl Sync for Window {}

static WINDOW: OnceLock<Window> = OnceLock::new();

pub fn window() -> Option<&'static Window> {
    WINDOW.get()
}

/// Initializes SDL's video, audio and game controller systems and opens a full-screen GLES2 window.
/// Tries 24-bit depth first and 16 after, always with the 8-bit stencil the renderer uses.
pub fn open_window(title: &CStr) -> Result<&'static Window, String> {
    if let Some(w) = WINDOW.get() {
        return Ok(w);
    }
    let s = sdl().map_err(str::to_string)?;
    unsafe {
        if (s.SDL_Init)(SDL_INIT_VIDEO | SDL_INIT_JOYSTICK | SDL_INIT_GAMECONTROLLER | SDL_INIT_AUDIO) != 0 {
            return Err(format!("SDL_Init: {}", error()));
        }
        (s.SDL_ShowCursor)(0);
        let mut last = String::new();
        for depth in [24, 16] {
            (s.SDL_GL_SetAttribute)(gl_attr::CONTEXT_PROFILE_MASK, gl_attr::PROFILE_ES);
            (s.SDL_GL_SetAttribute)(gl_attr::CONTEXT_MAJOR_VERSION, 2);
            (s.SDL_GL_SetAttribute)(gl_attr::CONTEXT_MINOR_VERSION, 0);
            (s.SDL_GL_SetAttribute)(gl_attr::RED_SIZE, 8);
            (s.SDL_GL_SetAttribute)(gl_attr::GREEN_SIZE, 8);
            (s.SDL_GL_SetAttribute)(gl_attr::BLUE_SIZE, 8);
            (s.SDL_GL_SetAttribute)(gl_attr::DEPTH_SIZE, depth);
            (s.SDL_GL_SetAttribute)(gl_attr::STENCIL_SIZE, 8);
            (s.SDL_GL_SetAttribute)(gl_attr::DOUBLEBUFFER, 1);
            let handle = (s.SDL_CreateWindow)(
                title.as_ptr(),
                SDL_WINDOWPOS_UNDEFINED,
                SDL_WINDOWPOS_UNDEFINED,
                640,
                480,
                SDL_WINDOW_OPENGL | SDL_WINDOW_SHOWN | SDL_WINDOW_FULLSCREEN_DESKTOP,
            );
            if handle.is_null() {
                last = format!("SDL_CreateWindow (depth {depth}): {}", error());
                continue;
            }
            if (s.SDL_GL_CreateContext)(handle).is_null() {
                last = format!("SDL_GL_CreateContext (depth {depth}): {}", error());
                continue;
            }
            // Vsync: the swap waits for the display, as vglWaitVblankStart did.
            (s.SDL_GL_SetSwapInterval)(1);
            let (mut width, mut height) = (0, 0);
            (s.SDL_GL_GetDrawableSize)(handle, &mut width, &mut height);
            println!("SDL window {width}x{height}, GLES2, depth {depth}, stencil 8");
            let _ = WINDOW.set(Window { handle, width, height });
            return Ok(WINDOW.get().unwrap());
        }
        Err(last)
    }
}

/// `eglGetProcAddress` through SDL: a GLES function by name.
pub fn gl_proc(name: &CStr) -> *const c_void {
    match sdl() {
        Ok(s) => unsafe { (s.SDL_GL_GetProcAddress)(name.as_ptr()) },
        Err(_) => core::ptr::null(),
    }
}

/// Shows the frame (waits for the display's vsync) and drops the window events nobody reads.
pub fn swap() {
    if let (Ok(s), Some(w)) = (sdl(), window()) {
        unsafe {
            (s.SDL_GL_SwapWindow)(w.handle);
            (s.SDL_PumpEvents)();
            (s.SDL_FlushEvents)(0, u32::MAX);
        }
    }
}
