use std::ffi::OsStr;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ELEVATION_REQUIRED, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectAssociateCompletionPortInformation,
    SetInformationJobObject, JOBOBJECT_ASSOCIATE_COMPLETION_PORT,
};
use windows_sys::Win32::System::SystemServices::{
    JOB_OBJECT_MSG_ABNORMAL_EXIT_PROCESS, JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO,
};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, GetExitCodeProcess, ResumeThread, TerminateProcess, WaitForSingleObject,
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, INFINITE, PROCESS_INFORMATION,
    STARTUPINFOW,
};
use windows_sys::Win32::System::IO::{
    CreateIoCompletionPort, GetQueuedCompletionStatus, OVERLAPPED,
};

use crate::TrackerError;

pub struct WaitOutcome {
    pub crashed: bool,
    pub exit_code: Option<i32>,
}

pub struct Spawned {
    process: HANDLE,
    thread: HANDLE,
    job: Option<Job>,
    pub pid: u32,
}

struct Job {
    handle: HANDLE,
    port: HANDLE,
}

impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.port);
            CloseHandle(self.handle);
        }
    }
}

impl Job {
    fn create() -> Result<Self, TrackerError> {
        let handle = unsafe { CreateJobObjectW(null(), null()) };
        if handle.is_null() {
            return Err(windows_error("CreateJobObjectW"));
        }

        let port = unsafe { CreateIoCompletionPort(INVALID_HANDLE_VALUE, null_mut(), 0, 1) };
        if port.is_null() {
            unsafe {
                CloseHandle(handle);
            }
            return Err(windows_error("CreateIoCompletionPort"));
        }

        let association = JOBOBJECT_ASSOCIATE_COMPLETION_PORT {
            CompletionKey: null_mut(),
            CompletionPort: port,
        };
        let ok = unsafe {
            SetInformationJobObject(
                handle,
                JobObjectAssociateCompletionPortInformation,
                &association as *const _ as *const _,
                size_of::<JOBOBJECT_ASSOCIATE_COMPLETION_PORT>() as u32,
            )
        };
        if ok == 0 {
            unsafe {
                CloseHandle(port);
                CloseHandle(handle);
            }
            return Err(windows_error("SetInformationJobObject"));
        }

        Ok(Self { handle, port })
    }
}

impl Drop for Spawned {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.thread);
            CloseHandle(self.process);
        }
    }
}

pub fn spawn(exe: &Path, cwd: &Path, args: &str) -> Result<Spawned, TrackerError> {
    let job = Job::create()?;

    let application = wide(application_path(exe).as_os_str());
    // Keep argv[0] in its normal form; some games use it as a path base.
    // The module itself is resolved from the verbatim lpApplicationName.
    let command_line = format!("\"{}\" {}", exe.display(), args);
    let mut command_line: Vec<u16> = command_line.encode_utf16().chain(Some(0)).collect();
    let current_dir = wide(verbatim(cwd).as_os_str());

    let startup = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut process = PROCESS_INFORMATION::default();

    let created = unsafe {
        CreateProcessW(
            application.as_ptr(),
            command_line.as_mut_ptr(),
            null(),
            null(),
            0,
            CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT | CREATE_NO_WINDOW,
            null(),
            current_dir.as_ptr(),
            &startup,
            &mut process,
        )
    };

    if created == 0 {
        let code = unsafe { GetLastError() };
        return if code == ERROR_ELEVATION_REQUIRED {
            Err(TrackerError::ElevationRequired)
        } else {
            Err(TrackerError::Windows(format!(
                "CreateProcessW failed with error {code}"
            )))
        };
    }

    let mut job = Some(job);
    let assigned = unsafe {
        AssignProcessToJobObject(job.as_ref().expect("job exists").handle, process.hProcess)
    };
    if assigned == 0 {
        tracing::warn!(
            error = unsafe { GetLastError() },
            "AssignProcessToJobObject failed; falling back to process wait"
        );
        job = None;
    }

    if unsafe { ResumeThread(process.hThread) } == u32::MAX {
        unsafe {
            TerminateProcess(process.hProcess, 1);
            CloseHandle(process.hThread);
            CloseHandle(process.hProcess);
        }
        return Err(windows_error("ResumeThread"));
    }

    Ok(Spawned {
        process: process.hProcess,
        thread: process.hThread,
        job,
        pid: process.dwProcessId,
    })
}

impl Spawned {
    pub fn wait(&self) -> Result<WaitOutcome, TrackerError> {
        let mut crashed = false;

        if let Some(job) = &self.job {
            loop {
                let mut message = 0_u32;
                let mut key = 0_usize;
                let mut overlapped: *mut OVERLAPPED = null_mut();
                let ok = unsafe {
                    GetQueuedCompletionStatus(
                        job.port,
                        &mut message,
                        &mut key,
                        &mut overlapped,
                        INFINITE,
                    )
                };
                if ok == 0 && overlapped.is_null() {
                    return Err(windows_error("GetQueuedCompletionStatus"));
                }
                match message {
                    JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO => break,
                    JOB_OBJECT_MSG_ABNORMAL_EXIT_PROCESS => crashed = true,
                    _ => {}
                }
            }
        } else {
            unsafe {
                WaitForSingleObject(self.process, INFINITE);
            }
        }

        let mut code = 0_u32;
        let ok = unsafe { GetExitCodeProcess(self.process, &mut code) };
        Ok(WaitOutcome {
            crashed,
            exit_code: if ok == 0 { None } else { Some(code as i32) },
        })
    }
}

fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}

fn verbatim(path: &Path) -> PathBuf {
    if !path.is_absolute() {
        return path.to_path_buf();
    }
    let text = path.to_string_lossy();
    if text.starts_with(r"\\?\") {
        path.to_path_buf()
    } else if let Some(rest) = text.strip_prefix(r"\\") {
        PathBuf::from(format!(r"\\?\UNC\{rest}"))
    } else {
        PathBuf::from(format!(r"\\?\{text}"))
    }
}

/// Use an extended-length path only when Windows needs it.
///
/// `CreateProcessW` applies compatibility shims (notably `RUNASADMIN`) to the
/// executable path. Passing a `\\?\` path bypasses those shims, so a game
/// marked "Run as administrator" starts unelevated, fails, and exits with 0.
/// Short paths must stay in their normal form so the elevation check works.
fn application_path(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    let normal = if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = text.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        text.to_string()
    };
    if normal.encode_utf16().count() < 260 {
        PathBuf::from(normal)
    } else if text.starts_with(r"\\?\") {
        path.to_path_buf()
    } else {
        verbatim(path)
    }
}

fn windows_error(operation: &str) -> TrackerError {
    let code = unsafe { GetLastError() };
    TrackerError::Windows(format!("{operation} failed with error {code}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_absolute_paths() {
        assert_eq!(
            verbatim(Path::new(r"D:\Games\Game\Game.exe")),
            PathBuf::from(r"\\?\D:\Games\Game\Game.exe")
        );
    }

    #[test]
    fn keeps_existing_verbatim_paths() {
        assert_eq!(
            verbatim(Path::new(r"\\?\D:\Games\Game.exe")),
            PathBuf::from(r"\\?\D:\Games\Game.exe")
        );
    }

    #[test]
    fn leaves_relative_paths_alone() {
        assert_eq!(verbatim(Path::new("Game.exe")), PathBuf::from("Game.exe"));
    }

    #[test]
    fn converts_unc_paths() {
        assert_eq!(
            verbatim(Path::new(r"\\server\share\Game.exe")),
            PathBuf::from(r"\\?\UNC\server\share\Game.exe")
        );
    }

    #[test]
    fn keeps_short_application_paths_in_normal_form() {
        assert_eq!(
            application_path(Path::new(r"D:\Games\Game\Game.exe")),
            PathBuf::from(r"D:\Games\Game\Game.exe")
        );
        assert_eq!(
            application_path(Path::new(r"\\?\D:\Games\Game\Game.exe")),
            PathBuf::from(r"D:\Games\Game\Game.exe")
        );
    }

    #[test]
    fn prefixes_only_long_application_paths() {
        let long = PathBuf::from(format!(r"D:\{}\\Game.exe", "a".repeat(260)));
        let prepared = application_path(&long);
        assert!(prepared.to_string_lossy().starts_with(r"\\?\"));
        assert_eq!(prepared, verbatim(&long));
    }
}
