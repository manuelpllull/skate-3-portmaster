//! The R36S build's twin of `ime.rs`. A handheld without a system keyboard: [`Keyboard::open`] reports that the
//! system refused it, which is what the callers already handle when another dialog is up, so names and park
//! titles keep their defaults. (An on-screen keyboard in the game's own UI is a later step.)

#[derive(Default)]
pub struct Keyboard;

impl Keyboard {
    pub fn open(&mut self, _title: &str, _max_len: usize) -> bool {
        false
    }

    pub fn open_with(&mut self, _title: &str, _text: &str, _max_len: usize) -> bool {
        false
    }

    pub fn running(&self) -> bool {
        false
    }

    pub fn poll(&mut self) -> Option<Option<String>> {
        None
    }
}
