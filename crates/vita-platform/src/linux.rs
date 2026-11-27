//! The R36S / PortMaster build's twin of `vita.rs`: the same names, backed by SDL2 (loaded at run time,
//! `sdl.rs`) and Linux. Pad polling, thread placement, audio output and memory figures.
//!
//! A handheld has no touch panels, so [`Sample`] carries no touches and the pad's own L1, R1, L3 and R3 stand
//! for LB, RB, L3 and R3 (the controls mapping already takes them for PS TV controllers).
use crate::controls::{self, sce, Area, Pad, Settings, Touch};
use crate::sdl::{self, axis, button};
use skate_core::input::xbox::XboxState;
use std::sync::atomic::{AtomicPtr, Ordering};

/// Kept for the callers' arrays; a handheld reports no touches.
pub const MAX_TOUCHES: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub pad: Pad,
    pub front: [Touch; MAX_TOUCHES],
    pub front_count: usize,
    pub rear: [Touch; MAX_TOUCHES],
    pub rear_count: usize,
}
impl Sample {
    pub fn front(&self) -> &[Touch] {
        &self.front[..self.front_count]
    }
    pub fn rear(&self) -> &[Touch] {
        &self.rear[..self.rear_count]
    }
}

/// The first game controller SDL knows (PortMaster hands SDL its mapping in `SDL_GAMECONTROLLERCONFIG`).
static CONTROLLER: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(core::ptr::null_mut());

fn controller() -> *mut core::ffi::c_void {
    let current = CONTROLLER.load(Ordering::Acquire);
    if !current.is_null() {
        return current;
    }
    let Ok(s) = sdl::sdl() else { return core::ptr::null_mut() };
    // SDL is initialized by the window's creation; before it, there is nothing to open.
    if sdl::window().is_none() {
        return core::ptr::null_mut();
    }
    unsafe {
        for index in 0..(s.SDL_NumJoysticks)() {
            if (s.SDL_IsGameController)(index) != 0 {
                let c = (s.SDL_GameControllerOpen)(index);
                if !c.is_null() {
                    println!("controller {index} opened");
                    CONTROLLER.store(c, Ordering::Release);
                    return c;
                }
            }
        }
    }
    core::ptr::null_mut()
}

/// A stick axis (-32768..32767, up and left negative) as the Vita's u8 (centre 128, up 0).
fn stick(value: i16) -> u8 {
    ((i32::from(value) >> 8) + 128).clamp(0, 255) as u8
}

/// The pad alone.
pub fn pad() -> Pad {
    let c = controller();
    let Ok(s) = sdl::sdl() else { return Pad::default() };
    if c.is_null() {
        return Pad::default();
    }
    unsafe {
        (s.SDL_GameControllerUpdate)();
        let down = |b: i32| (s.SDL_GameControllerGetButton)(c, b) != 0;
        let trigger = |a: i32| (s.SDL_GameControllerGetAxis)(c, a) > 8000;
        let mut buttons = 0u32;
        let mut set = |on: bool, bit: u32| {
            if on {
                buttons |= bit;
            }
        };
        // PortMaster's mapping names the buttons by their labels on the R36S (Nintendo layout): the label A button is
        // the east one, B south, X north, Y west. The game's Xbox positions are south = A (Cross), east = B (Circle),
        // west = X (Square), north = Y (Triangle), so the labels cross over.
        set(down(button::B), sce::CROSS);
        set(down(button::A), sce::CIRCLE);
        set(down(button::Y), sce::SQUARE);
        set(down(button::X), sce::TRIANGLE);
        set(down(button::START), sce::START);
        set(down(button::BACK), sce::SELECT);
        set(down(button::DPAD_UP), sce::UP);
        set(down(button::DPAD_DOWN), sce::DOWN);
        set(down(button::DPAD_LEFT), sce::LEFT);
        set(down(button::DPAD_RIGHT), sce::RIGHT);
        set(down(button::LEFTSHOULDER), sce::L1);
        set(down(button::RIGHTSHOULDER), sce::R1);
        set(down(button::LEFTSTICK), sce::L3);
        set(down(button::RIGHTSTICK), sce::R3);
        // L2 and R2 are digital on the R36S; PortMaster's mapping may present them as buttons or as axes.
        set(trigger(axis::TRIGGERLEFT), sce::LTRIGGER);
        set(trigger(axis::TRIGGERRIGHT), sce::RTRIGGER);
        Pad {
            buttons,
            lx: stick((s.SDL_GameControllerGetAxis)(c, axis::LEFTX)),
            ly: stick((s.SDL_GameControllerGetAxis)(c, axis::LEFTY)),
            rx: stick((s.SDL_GameControllerGetAxis)(c, axis::RIGHTX)),
            ry: stick((s.SDL_GameControllerGetAxis)(c, axis::RIGHTY)),
        }
    }
}

/// Pad input, set up for the controls mapping.
pub struct Input {
    pub front_area: Area,
    pub rear_area: Area,
}

impl Input {
    pub fn new() -> Self {
        // No panels: an empty area, so no touch could land in a zone.
        let none = Area { min_x: 0, min_y: 0, max_x: 0, max_y: 0 };
        Self { front_area: none, rear_area: none }
    }

    /// The latest pad state (non-blocking; call once per sim tick).
    pub fn poll(&self) -> Sample {
        let empty = [Touch { x: 0, y: 0 }; MAX_TOUCHES];
        Sample { pad: pad(), front: empty, front_count: 0, rear: empty, rear_count: 0 }
    }

    pub fn xbox(&self, sample: &Sample, settings: &Settings) -> XboxState {
        controls::map(sample.pad, sample.front(), self.front_area, sample.rear(), self.rear_area, settings)
    }
}

impl Default for Input {
    fn default() -> Self {
        Self::new()
    }
}

/// The Vita's benchmark clocks have no counterpart: the governor is the launcher's business.
pub fn set_clocks() -> [i32; 4] {
    [0; 4]
}

unsafe extern "C" {
    fn sched_setaffinity(pid: i32, size: usize, mask: *const u64) -> i32;
    fn setpriority(which: i32, who: u32, prio: i32) -> i32;
    fn gettid() -> i32;
}

/// Pins the calling thread to one core. The R36S has four, numbered 0-3; the Vita's three user cores 0-2
/// map onto cores 1-3 and the main thread's own core 0 stays with the system (SDL, the display driver).
pub fn pin_current_thread(core: u32) -> i32 {
    allow_current_thread_on(&[core])
}

/// Lets the calling thread run on any of `cores` (Vita user cores 0-2, as the callers write them).
pub fn allow_current_thread_on(cores: &[u32]) -> i32 {
    let mask = cores.iter().fold(0u64, |m, &c| m | 1 << (c + 1).min(3));
    unsafe { sched_setaffinity(0, 8, &mask) }
}

/// Vita priorities run 64-191, lower is more urgent. Linux's nice is -20..19: the same order, the
/// thread's own (an unprivileged process can only lower its priority, so a failure is not an error).
pub fn set_current_thread_priority(priority: i32) -> i32 {
    let nice = ((priority - 128) / 6).clamp(-10, 10);
    unsafe { setpriority(0, gettid() as u32, nice) }
}

/// The screen stays on while the frontend runs (EmulationStation's own power policy decides).
pub fn keep_awake() {}

/// The thread's FPSCR does not exist here: aarch64's default mode is IEEE.
pub fn fpscr() -> u32 {
    0
}

/// Audio output frames per sim-side buffer (5.3 ms at 48 kHz), as the Vita's.
pub const AUDIO_FRAMES: usize = 256;
pub const AUDIO_RATE: u32 = 48_000;
/// SDL asks for this many frames per callback (a few buffers at once: the R36S's cores are slower than a
/// 5 ms deadline wants).
const CALLBACK_FRAMES: usize = AUDIO_FRAMES * 4;

struct AudioState {
    fill: Box<dyn FnMut(&mut [i16]) + Send>,
    buffer: [i16; AUDIO_FRAMES * 2],
}

unsafe extern "C" fn audio_callback(user: *mut core::ffi::c_void, stream: *mut u8, len: core::ffi::c_int) {
    let state = unsafe { &mut *user.cast::<AudioState>() };
    let out = unsafe { core::slice::from_raw_parts_mut(stream.cast::<i16>(), len as usize / 2) };
    for chunk in out.chunks_mut(AUDIO_FRAMES * 2) {
        if chunk.len() == AUDIO_FRAMES * 2 {
            (state.fill)(chunk);
        } else {
            (state.fill)(&mut state.buffer);
            chunk.copy_from_slice(&state.buffer[..chunk.len()]);
        }
    }
}

/// Starts the audio output: SDL's device, 48 kHz stereo 16-bit. `fill` writes `AUDIO_FRAMES` interleaved
/// stereo frames per call, from SDL's audio thread. False if the device did not open.
pub fn start_audio(fill: impl FnMut(&mut [i16]) + Send + 'static) -> bool {
    let Ok(s) = sdl::sdl() else { return false };
    let state = Box::leak(Box::new(AudioState { fill: Box::new(fill), buffer: [0; AUDIO_FRAMES * 2] }));
    let want = sdl::AudioSpec {
        freq: AUDIO_RATE as i32,
        format: sdl::AUDIO_S16SYS,
        channels: 2,
        silence: 0,
        samples: CALLBACK_FRAMES as u16,
        padding: 0,
        size: 0,
        callback: Some(audio_callback),
        userdata: (state as *mut AudioState).cast(),
    };
    let mut have: sdl::AudioSpec = unsafe { core::mem::zeroed() };
    unsafe {
        // Allow no changes: the retail audio host renders 48 kHz stereo and nothing else.
        let device = (s.SDL_OpenAudioDevice)(core::ptr::null(), 0, &want, &mut have, 0);
        if device == 0 {
            println!("audio: SDL_OpenAudioDevice failed: {}", sdl::error());
            return false;
        }
        (s.SDL_PauseAudioDevice)(device, 0);
    }
    true
}

/// Memory in use and the arena, from `/proc/self/statm` (resident pages, total pages).
pub fn heap() -> (usize, usize) {
    let (used, arena, _, _) = heap_detail();
    (used, arena)
}

/// (bytes in use, arena size, bytes free, free chunks): resident, mapped and the system's available memory.
pub fn heap_detail() -> (usize, usize, usize, usize) {
    let statm = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let mut fields = statm.split_whitespace().filter_map(|f| f.parse::<usize>().ok());
    let (total, resident) = (fields.next().unwrap_or(0) * 4096, fields.next().unwrap_or(0) * 4096);
    (resident, total, free_memory().0, 0)
}

/// (available RAM, 0, 0) in bytes, from `/proc/meminfo`'s MemAvailable: what no process has taken.
pub fn free_memory() -> (usize, usize, usize) {
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let available = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemAvailable:"))
        .and_then(|v| v.split_whitespace().next()?.parse::<usize>().ok())
        .unwrap_or(0);
    (available * 1024, 0, 0)
}
