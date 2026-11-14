#[cfg(windows)]
mod windows_impl {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Threading::{CreateMutexW, OpenMutexW};

    pub const UI_MUTEX_NAME: &str = "Local\\AntropicLauncher.UiMutex";

    pub struct UiMutex(HANDLE);

    // The handle is owned by this process and only used to keep the named
    // mutex alive for the lifetime of the launcher.
    unsafe impl Send for UiMutex {}
    unsafe impl Sync for UiMutex {}

    impl Drop for UiMutex {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    fn wide(name: &str) -> Vec<u16> {
        OsStr::new(name).encode_wide().chain(Some(0)).collect()
    }

    pub fn create_ui_mutex() -> std::io::Result<UiMutex> {
        let name = wide(UI_MUTEX_NAME);
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if handle.is_null() {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(UiMutex(handle))
        }
    }

    pub fn ui_running() -> bool {
        let name = wide(UI_MUTEX_NAME);
        let handle = unsafe { OpenMutexW(0x0010_0000, 0, name.as_ptr()) };
        if handle.is_null() {
            false
        } else {
            unsafe {
                CloseHandle(handle);
            }
            true
        }
    }
}

#[cfg(windows)]
pub use windows_impl::{create_ui_mutex, ui_running, UiMutex, UI_MUTEX_NAME};
