//! Tiny platform layer: persistent save and haptics.
//! On the web these call into `web/hearthpile.js` (a miniquad plugin);
//! on desktop they use a local file.

#[cfg(target_arch = "wasm32")]
mod imp {
    unsafe extern "C" {
        fn hp_save(ptr: *const u8, len: u32);
        fn hp_load_len() -> u32;
        fn hp_load(ptr: *mut u8, len: u32);
        fn hp_vibrate(ms: u32);
        fn hp_now() -> f64;
    }

    pub fn now_secs() -> f64 {
        unsafe { hp_now() }
    }

    pub fn save(s: &str) {
        unsafe { hp_save(s.as_ptr(), s.len() as u32) }
    }
    pub fn load() -> Option<String> {
        let n = unsafe { hp_load_len() };
        if n == 0 {
            return None;
        }
        let mut buf = vec![0u8; n as usize];
        unsafe { hp_load(buf.as_mut_ptr(), n) };
        String::from_utf8(buf).ok()
    }
    pub fn vibrate(ms: u32) {
        if super::vibration_on() {
            unsafe { hp_vibrate(ms) }
        }
    }

    /// Lets the JS plugin's version check find us.
    #[unsafe(no_mangle)]
    pub extern "C" fn hearthpile_crate_version() -> u32 {
        1
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    const PATH: &str = "hearthpile_save.txt";
    pub fn save(s: &str) {
        let _ = std::fs::write(PATH, s);
    }
    pub fn load() -> Option<String> {
        std::fs::read_to_string(PATH).ok()
    }
    pub fn vibrate(_ms: u32) {}
    pub fn now_secs() -> f64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
    }
}

use std::sync::atomic::{AtomicBool, Ordering};
static VIBRATION: AtomicBool = AtomicBool::new(true);
pub fn set_vibration(on: bool) {
    VIBRATION.store(on, Ordering::Relaxed);
}
#[allow(dead_code)]
pub fn vibration_on() -> bool {
    VIBRATION.load(Ordering::Relaxed)
}

pub use imp::{load, now_secs, save, vibrate};
