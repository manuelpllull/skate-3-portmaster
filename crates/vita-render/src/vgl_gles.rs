//! The R36S / PortMaster build's GL: the same names and signatures as vitaGL's (`vgl.rs`), over the device's
//! GLES2 driver. SDL2 opens the window and context (`vita_platform::sdl`, loaded at run time); every GL function is
//! looked up by name once, and the wrappers call through the table.
//!
//! The game draws a 960 x 544 frame. On the R36S's 640 x 480 panel the frame is stretched over the whole panel,
//! drawn by the GPU at that size (not scaled up afterwards): `glViewport` maps the game's rectangle into it, and
//! so the picture fills the screen whatever its aspect ratio.
//!
//! A submodule of `vgl.rs`, re-exported there; the types and constants are its.

use super::*;
use std::ffi::CString;
use std::sync::OnceLock;
use vita_platform::sdl;

pub const GL_SCISSOR_TEST: GLenum = 0x0C11;
pub const GL_EXTENSIONS: GLenum = 0x1F03;
pub const GL_DEPTH_STENCIL_OES: GLenum = 0x84F9;

macro_rules! gles_functions {
    ($( fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?; )*) => {
        struct Table {
            $( $name: unsafe extern "C" fn($($ty),*) $(-> $ret)?, )*
            // Where the GLES signature is not the declared one (see the wrappers below).
            glBufferData: unsafe extern "C" fn(GLenum, isize, *const c_void, GLenum),
            glCompressedTexImage2D: unsafe extern "C" fn(GLenum, GLint, GLenum, GLsizei, GLsizei, GLint, GLsizei, *const c_void),
            glViewport: unsafe extern "C" fn(GLint, GLint, GLsizei, GLsizei),
            glScissor: unsafe extern "C" fn(GLint, GLint, GLsizei, GLsizei),
            glGetString: unsafe extern "C" fn(GLenum) -> *const u8,
        }
        impl Table {
            fn load() -> Result<Self, String> {
                fn find(name: &str) -> Result<*const c_void, String> {
                    let c = CString::new(name).unwrap();
                    let p = sdl::gl_proc(&c);
                    if p.is_null() { Err(format!("GLES function {name} not found")) } else { Ok(p) }
                }
                unsafe {
                    Ok(Self {
                        $( $name: core::mem::transmute::<*const c_void, unsafe extern "C" fn($($ty),*) $(-> $ret)?>(find(stringify!($name))?), )*
                        glBufferData: core::mem::transmute(find("glBufferData")?),
                        glCompressedTexImage2D: core::mem::transmute(find("glCompressedTexImage2D")?),
                        glViewport: core::mem::transmute(find("glViewport")?),
                        glScissor: core::mem::transmute(find("glScissor")?),
                        glGetString: core::mem::transmute(find("glGetString")?),
                    })
                }
            }
        }
        $(
            pub unsafe fn $name($($arg: $ty),*) $(-> $ret)? {
                unsafe { (table().$name)($($arg),*) }
            }
        )*
    };
}

gles_functions! {
    fn glClearColor(r: GLfloat, g: GLfloat, b: GLfloat, a: GLfloat);
    fn glClear(mask: GLbitfield);
    fn glCreateShader(kind: GLenum) -> GLuint;
    fn glShaderSource(shader: GLuint, count: GLsizei, string: *const *const GLchar, length: *const GLint);
    fn glCompileShader(shader: GLuint);
    fn glGetShaderiv(shader: GLuint, pname: GLenum, params: *mut GLint);
    fn glGetShaderInfoLog(shader: GLuint, max_length: GLsizei, length: *mut GLsizei, info_log: *mut GLchar);
    fn glCreateProgram() -> GLuint;
    fn glAttachShader(program: GLuint, shader: GLuint);
    fn glBindAttribLocation(program: GLuint, index: GLuint, name: *const GLchar);
    fn glLinkProgram(program: GLuint);
    fn glGetProgramiv(program: GLuint, pname: GLenum, params: *mut GLint);
    fn glGetProgramInfoLog(program: GLuint, max_length: GLsizei, length: *mut GLsizei, info_log: *mut GLchar);
    fn glUseProgram(program: GLuint);
    fn glGetUniformLocation(program: GLuint, name: *const GLchar) -> GLint;
    fn glUniform1f(location: GLint, v0: GLfloat);
    fn glUniform2f(location: GLint, v0: GLfloat, v1: GLfloat);
    fn glGenBuffers(n: GLsizei, buffers: *mut GLuint);
    fn glBindBuffer(target: GLenum, buffer: GLuint);
    fn glEnableVertexAttribArray(index: GLuint);
    fn glVertexAttribPointer(index: GLuint, size: GLint, kind: GLenum, normalized: GLboolean, stride: GLsizei, pointer: *const c_void);
    fn glDrawArrays(mode: GLenum, first: GLint, count: GLsizei);
    fn glGenTextures(n: GLsizei, textures: *mut GLuint);
    fn glReadPixels(x: GLint, y: GLint, width: GLsizei, height: GLsizei, format: GLenum, type_: GLenum, data: *mut c_void);
    fn glDeleteTextures(n: GLsizei, textures: *const GLuint);
    fn glDeleteBuffers(n: GLsizei, buffers: *const GLuint);
    fn glBindTexture(target: GLenum, texture: GLuint);
    fn glActiveTexture(texture: GLenum);
    fn glTexParameteri(target: GLenum, pname: GLenum, param: GLint);
    fn glTexImage2D(target: GLenum, level: GLint, internal_format: GLint, width: GLsizei, height: GLsizei, border: GLint, format: GLenum, kind: GLenum, data: *const c_void);
    fn glUniform1i(location: GLint, v0: GLint);
    fn glEnable(cap: GLenum);
    fn glDisable(cap: GLenum);
    fn glBlendFunc(sfactor: GLenum, dfactor: GLenum);
    fn glDepthFunc(func: GLenum);
    fn glDepthMask(flag: GLboolean);
    fn glColorMask(red: GLboolean, green: GLboolean, blue: GLboolean, alpha: GLboolean);
    fn glStencilFunc(func: GLenum, reference: GLint, mask: GLuint);
    fn glStencilOp(sfail: GLenum, dpfail: GLenum, dppass: GLenum);
    fn glStencilMask(mask: GLuint);
    fn glClearStencil(s: GLint);
    fn glClearDepthf(depth: GLfloat);
    fn glCullFace(mode: GLenum);
    fn glFrontFace(mode: GLenum);
    fn glDisableVertexAttribArray(index: GLuint);
    fn glDrawElements(mode: GLenum, count: GLsizei, kind: GLenum, indices: *const c_void);
    fn glGenerateMipmap(target: GLenum);
    fn glUniform3f(location: GLint, v0: GLfloat, v1: GLfloat, v2: GLfloat);
    fn glUniform4f(location: GLint, v0: GLfloat, v1: GLfloat, v2: GLfloat, v3: GLfloat);
    fn glUniform3fv(location: GLint, count: GLsizei, value: *const GLfloat);
    fn glUniform4fv(location: GLint, count: GLsizei, value: *const GLfloat);
    fn glUniformMatrix4fv(location: GLint, count: GLsizei, transpose: GLboolean, value: *const GLfloat);
}

static TABLE: OnceLock<Table> = OnceLock::new();

fn table() -> &'static Table {
    TABLE.get().expect("GLES used before vglInitExtended")
}

/// The game's frame on the panel: (x offset, y offset, x scale, y scale). The frame fills the whole panel, so the
/// picture is stretched to the panel's aspect ratio (4:3 on the R36S, whatever the game's own is).
static FRAME: OnceLock<(f32, f32, f32, f32)> = OnceLock::new();

/// `glBufferData` with its size as the GLES `GLsizeiptr` (the vitaGL declaration is a 32-bit `GLsizei`).
pub unsafe fn glBufferData(target: GLenum, size: GLsizei, data: *const c_void, usage: GLenum) {
    unsafe { (table().glBufferData)(target, size as isize, data, usage) }
}

/// The game's viewport (960 x 544 coordinates) inside the panel's picture.
/// The 3D passes: the whole panel.
pub unsafe fn set_scene_viewport() {
    if let Some(w) = sdl::window() {
        unsafe { (table().glViewport)(0, 0, w.width, w.height) };
    }
}

/// The HUD and menus: the game's own frame, in its proportions, where `frame_rect` says.
pub unsafe fn set_ui_viewport() {
    let (x, y, w, h) = frame_rect();
    unsafe { (table().glViewport)(x, y, w, h) };
}

pub unsafe fn glViewport(x: GLint, y: GLint, width: GLsizei, height: GLsizei) {
    let (ox, oy, sx, sy) = FRAME.get().copied().unwrap_or((0.0, 0.0, 1.0, 1.0));
    let map = |v: i32, o: f32, s: f32| (o + v as f32 * s).round() as i32;
    unsafe { (table().glViewport)(map(x, ox, sx), map(y, oy, sy), (width as f32 * sx).round() as i32, (height as f32 * sy).round() as i32) }
}

fn has_extension(name: &str) -> bool {
    static EXTENSIONS: OnceLock<String> = OnceLock::new();
    EXTENSIONS
        .get_or_init(|| {
            let p = unsafe { (table().glGetString)(GL_EXTENSIONS) };
            if p.is_null() { String::new() } else { unsafe { core::ffi::CStr::from_ptr(p.cast()) }.to_string_lossy().into_owned() }
        })
        .split_whitespace()
        .any(|e| e == name)
}

/// Compressed texture upload. S3TC (DXT1 and DXT5) goes straight to the GPU when the driver has it; if not, the
/// level is decoded to RGBA8 here (four times the memory of DXT5, eight of DXT1: the log says so once).
pub unsafe fn glCompressedTexImage2D(target: GLenum, level: GLint, internal_format: GLenum, width: GLsizei, height: GLsizei, border: GLint, image_size: GLsizei, data: *const c_void) {
    static S3TC: OnceLock<bool> = OnceLock::new();
    let native = *S3TC.get_or_init(|| {
        let ok = has_extension("GL_EXT_texture_compression_s3tc");
        println!("S3TC textures: {}", if ok { "native" } else { "decoded on the CPU (driver has no GL_EXT_texture_compression_s3tc)" });
        ok
    });
    if native {
        unsafe { (table().glCompressedTexImage2D)(target, level, internal_format, width, height, border, image_size, data) };
        return;
    }
    let dxt5 = internal_format == GL_COMPRESSED_RGBA_S3TC_DXT5_EXT;
    let bytes = unsafe { core::slice::from_raw_parts(data.cast::<u8>(), image_size as usize) };
    let rgba = decode_s3tc(bytes, width as usize, height as usize, dxt5);
    unsafe { glTexImage2D(target, level, GL_RGBA as GLint, width, height, 0, GL_RGBA, GL_UNSIGNED_BYTE, rgba.as_ptr().cast()) };
}

/// Decodes DXT1 (8 bytes per 4 x 4 block) or DXT5 (16 bytes) to RGBA8.
fn decode_s3tc(data: &[u8], width: usize, height: usize, dxt5: bool) -> Vec<u8> {
    let block = if dxt5 { 16 } else { 8 };
    let (bw, bh) = (width.div_ceil(4).max(1), height.div_ceil(4).max(1));
    let mut out = vec![0u8; width * height * 4];
    let rgb565 = |c: u16| {
        let (r, g, b) = ((c >> 11) & 31, (c >> 5) & 63, c & 31);
        [(r << 3 | r >> 2) as u8, (g << 2 | g >> 4) as u8, (b << 3 | b >> 2) as u8]
    };
    for by in 0..bh {
        for bx in 0..bw {
            let Some(b) = data.get((by * bw + bx) * block..(by * bw + bx + 1) * block) else { return out };
            let colour = if dxt5 { &b[8..] } else { b };
            let (c0, c1) = (u16::from_le_bytes([colour[0], colour[1]]), u16::from_le_bytes([colour[2], colour[3]]));
            let (p0, p1) = (rgb565(c0), rgb565(c1));
            let mix = |a: u8, b: u8, wa: u32, wb: u32, d: u32| ((u32::from(a) * wa + u32::from(b) * wb) / d) as u8;
            let mut palette = [[0u8; 4]; 4];
            palette[0] = [p0[0], p0[1], p0[2], 255];
            palette[1] = [p1[0], p1[1], p1[2], 255];
            if c0 > c1 || dxt5 {
                palette[2] = [mix(p0[0], p1[0], 2, 1, 3), mix(p0[1], p1[1], 2, 1, 3), mix(p0[2], p1[2], 2, 1, 3), 255];
                palette[3] = [mix(p0[0], p1[0], 1, 2, 3), mix(p0[1], p1[1], 1, 2, 3), mix(p0[2], p1[2], 1, 2, 3), 255];
            } else {
                palette[2] = [mix(p0[0], p1[0], 1, 1, 2), mix(p0[1], p1[1], 1, 1, 2), mix(p0[2], p1[2], 1, 1, 2), 255];
                palette[3] = [0, 0, 0, 0];
            }
            let indices = u32::from_le_bytes([colour[4], colour[5], colour[6], colour[7]]);
            let mut alpha = [255u8; 16];
            if dxt5 {
                let (a0, a1) = (b[0], b[1]);
                let mut table = [0u8; 8];
                table[0] = a0;
                table[1] = a1;
                for i in 1..7u32 {
                    table[(i + 1) as usize] = if a0 > a1 {
                        ((u32::from(a0) * (7 - i) + u32::from(a1) * i) / 7) as u8
                    } else if i < 5 {
                        ((u32::from(a0) * (5 - i) + u32::from(a1) * i) / 5) as u8
                    } else {
                        0
                    };
                }
                if a0 <= a1 {
                    table[7] = 255;
                }
                let bits = u64::from_le_bytes([b[2], b[3], b[4], b[5], b[6], b[7], 0, 0]);
                for (i, a) in alpha.iter_mut().enumerate() {
                    *a = table[((bits >> (3 * i)) & 7) as usize];
                }
            }
            for py in 0..4 {
                for px in 0..4 {
                    let (x, y) = (bx * 4 + px, by * 4 + py);
                    if x >= width || y >= height {
                        continue;
                    }
                    let mut texel = palette[((indices >> (2 * (py * 4 + px))) & 3) as usize];
                    if dxt5 {
                        texel[3] = alpha[py * 4 + px];
                    }
                    out[(y * width + x) * 4..][..4].copy_from_slice(&texel);
                }
            }
        }
    }
    out
}

/// Opens the window and context, loads GLES, and works out where the game's frame goes on the panel. Returns
/// `GL_FALSE`: the framebuffer is whatever the panel is (the frame is stretched to fill it, not shrunk to fall back).
pub unsafe fn vglInitExtended(_legacy_pool: c_int, width: c_int, height: c_int, _ram_threshold: c_int, _msaa: c_int) -> GLboolean {
    let window = match sdl::open_window(c"skate") {
        Ok(w) => w,
        Err(e) => {
            println!("cannot open the display: {e}");
            std::process::exit(1);
        }
    };
    match Table::load() {
        Ok(t) => {
            let _ = TABLE.set(t);
        }
        Err(e) => {
            println!("{e}");
            std::process::exit(1);
        }
    }
    // The HUD keeps its own proportions in the middle of the panel; the 3D world takes the whole panel.
    let scale = (window.width as f32 / width as f32).min(window.height as f32 / height as f32);
    let (ox, oy) = ((window.width as f32 - width as f32 * scale) / 2.0, (window.height as f32 - height as f32 * scale) / 2.0);
    let _ = FRAME.set((ox, oy, scale, scale));
    crate::math::set_frame_aspect(window.width as f32 / window.height as f32);
    println!("HUD {width}x{height} at {:.0}x{:.0}, offset {:.0},{:.0}; 3D world on the whole {}x{}", width as f32 * scale, height as f32 * scale, ox, oy, window.width, window.height);
    unsafe {
        // Clear both buffers to black, so no stale frame shows past the picture's edge.
        glClearColor(0.0, 0.0, 0.0, 1.0);
        for _ in 0..2 {
            glClear(GL_COLOR_BUFFER_BIT);
            sdl::swap();
        }
        (table().glScissor)(0, 0, window.width, window.height);
        glEnable(GL_SCISSOR_TEST);
    }
    GL_FALSE
}

/// Vsync is the swap interval SDL set; nothing to do.
pub unsafe fn vglWaitVblankStart(_enable: GLboolean) {}

pub unsafe fn vglSwapBuffers(_has_commondialog: GLboolean) {
    sdl::swap();
}

/// The vitaGL pools have no counterpart: report the system's available memory for each kind.
pub unsafe fn vglMemFree(_kind: c_int) -> usize {
    vita_platform::vita::free_memory().0
}

pub unsafe fn vglMemTotal(_kind: c_int) -> usize {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|m| m.lines().find_map(|l| l.strip_prefix("MemTotal:")?.split_whitespace().next()?.parse::<usize>().ok()))
        .unwrap_or(0)
        * 1024
}

/// The frame's size on the panel and its offset, for `read_rgba` and the screenshot.
/// The window's size in pixels (the panel's own).
pub fn window_size() -> (i32, i32) {
    sdl::window().map(|w| (w.width, w.height)).unwrap_or((crate::math::WIDTH, crate::math::HEIGHT))
}

pub fn frame_rect() -> (i32, i32, i32, i32) {
    let (ox, oy, sx, sy) = FRAME.get().copied().unwrap_or((0.0, 0.0, 1.0, 1.0));
    (ox.round() as i32, oy.round() as i32, (crate::math::WIDTH as f32 * sx).round() as i32, (crate::math::HEIGHT as f32 * sy).round() as i32)
}
