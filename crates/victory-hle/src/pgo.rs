//! Profile-guided optimisation: the profile of an instrumented build
//! (`RUSTFLAGS="-Cprofile-generate=<dir> --cfg victory_pgo"`). Elsewhere
//! both functions do nothing.
//!
//! The title ends with `TerminateProcess` (lifecycle.rs), which skips the
//! profiler's own write at exit, and the launcher ends a process that is
//! slow to close. So the counters are written to `pgo-data` beside
//! `victory.exe` every 30 seconds, when the title is asked to end, and just
//! before the process ends. Each process writes one file (`%p`, its id),
//! overwritten each time with the counts so far.

#[cfg(victory_pgo)]
mod imp {
    use std::ffi::{CString, c_char};

    unsafe extern "C" {
        fn __llvm_profile_write_file() -> i32;
        fn __llvm_profile_set_filename(name: *const c_char);
    }

    /// Names the profile file and starts the periodic writes.
    pub fn start() {
        let dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("pgo-data")));
        if let Some(dir) = dir {
            let _ = std::fs::create_dir_all(&dir);
            if let Ok(name) = CString::new(dir.join("victory-%p.profraw").to_string_lossy().into_owned()) {
                // SAFETY: the runtime keeps the pointer, so the string is leaked on purpose.
                unsafe { __llvm_profile_set_filename(name.into_raw()) };
            }
        }
        let _ = std::thread::Builder::new().name("victory-pgo".into()).spawn(|| {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(30));
                dump();
            }
        });
    }

    /// Writes the counts so far (one writer at a time).
    pub fn dump() {
        static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: the profiler runtime's own entry point; it copies the counters out.
        unsafe { __llvm_profile_write_file() };
    }
}

#[cfg(not(victory_pgo))]
mod imp {
    pub fn start() {}
    pub fn dump() {}
}

pub use imp::{dump, start};
