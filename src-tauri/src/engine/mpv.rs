//! Minimal wrapper around the libmpv client API, loaded at runtime.
use libloading::Library;
use std::ffi::{CStr, CString, c_char, c_int, c_void};

type Handle = *mut c_void;

pub struct Mpv {
    handle: Handle,
    set_option: unsafe extern "C" fn(Handle, *const c_char, *const c_char) -> c_int,
    set_property: unsafe extern "C" fn(Handle, *const c_char, *const c_char) -> c_int,
    get_property: unsafe extern "C" fn(Handle, *const c_char) -> *mut c_char,
    command: unsafe extern "C" fn(Handle, *const *const c_char) -> c_int,
    free: unsafe extern "C" fn(*mut c_void),
    destroy: unsafe extern "C" fn(Handle),
    _lib: Library,
}

// SAFETY: the libmpv client API is thread-safe.
unsafe impl Send for Mpv {}
unsafe impl Sync for Mpv {}

macro_rules! symbol {
    ($lib:ident, $name:literal) => {
        unsafe { *$lib.get($name).map_err(|e| e.to_string())? }
    };
}

fn text(value: &str) -> Result<CString, String> {
    CString::new(value).map_err(|e| e.to_string())
}

fn check(code: c_int, what: &str) -> Result<(), String> {
    if code < 0 { Err(format!("libmpv: {what} gagal ({code})")) } else { Ok(()) }
}

fn open_library() -> Result<Library, String> {
    let names: &[&str] = if cfg!(windows) { &["libmpv-2.dll"] } else { &["libmpv.so.2", "libmpv.so"] };
    names
        .iter()
        .find_map(|name| unsafe { Library::new(name) }.ok())
        .ok_or_else(|| "libmpv tidak ditemukan".to_string())
}

impl Mpv {
    pub fn new(options: &[(&str, &str)]) -> Result<Self, String> {
        let lib = open_library()?;
        let create: unsafe extern "C" fn() -> Handle = symbol!(lib, b"mpv_create\0");
        let initialize: unsafe extern "C" fn(Handle) -> c_int = symbol!(lib, b"mpv_initialize\0");
        let set_option = symbol!(lib, b"mpv_set_option_string\0");
        let set_property = symbol!(lib, b"mpv_set_property_string\0");
        let get_property = symbol!(lib, b"mpv_get_property_string\0");
        let command = symbol!(lib, b"mpv_command\0");
        let free = symbol!(lib, b"mpv_free\0");
        let destroy = symbol!(lib, b"mpv_terminate_destroy\0");

        let handle = unsafe { create() };
        if handle.is_null() {
            return Err("libmpv gagal dibuat".into());
        }
        let mpv = Mpv { handle, set_option, set_property, get_property, command, free, destroy, _lib: lib };
        // Unused built-in scripts. Names vary between mpv versions, so unknown ones are skipped.
        for name in ["load-stats-overlay", "load-osd-console", "load-console", "load-auto-profiles", "load-select", "load-positioning", "load-commands", "load-context-menu", "osc", "ytdl"] {
            let (n, v) = (text(name)?, text("no")?);
            let _ = unsafe { (mpv.set_option)(mpv.handle, n.as_ptr(), v.as_ptr()) };
        }
        for (name, value) in options {
            let (n, v) = (text(name)?, text(value)?);
            check(unsafe { (mpv.set_option)(mpv.handle, n.as_ptr(), v.as_ptr()) }, name)?;
        }
        check(unsafe { initialize(mpv.handle) }, "initialize")?;
        Ok(mpv)
    }

    pub fn set(&self, name: &str, value: &str) -> Result<(), String> {
        let (n, v) = (text(name)?, text(value)?);
        check(unsafe { (self.set_property)(self.handle, n.as_ptr(), v.as_ptr()) }, name)
    }

    pub fn get(&self, name: &str) -> Option<String> {
        let n = text(name).ok()?;
        let raw = unsafe { (self.get_property)(self.handle, n.as_ptr()) };
        if raw.is_null() {
            return None;
        }
        let value = unsafe { CStr::from_ptr(raw) }.to_string_lossy().into_owned();
        unsafe { (self.free)(raw.cast()) };
        Some(value)
    }

    pub fn command(&self, args: &[&str]) -> Result<(), String> {
        let owned = args.iter().map(|a| text(a)).collect::<Result<Vec<_>, _>>()?;
        let mut pointers: Vec<*const c_char> = owned.iter().map(|a| a.as_ptr()).collect();
        pointers.push(std::ptr::null());
        check(unsafe { (self.command)(self.handle, pointers.as_ptr()) }, args[0])
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.handle) }
    }
}
