use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::mpsc;

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, FILETIME, GENERIC_WRITE, GetLastError, HANDLE,
    INVALID_HANDLE_VALUE,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_NONE, OPEN_EXISTING, PIPE_ACCESS_INBOUND, ReadFile, WriteFile,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE, PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess, GetProcessTimes};
use windows::core::PCWSTR;

use super::InstanceCommand;

const WINDOWS_TO_UNIX_EPOCH_100NS: u64 = 116_444_736_000_000_000;
const MUTEX_NAME: &str = "Local\\rustyfiles-prayer-single-instance";
const PIPE_NAME: &str = "\\\\.\\pipe\\rustyfiles-prayer-ipc";

pub struct MutexGuard(HANDLE);

impl Drop for MutexGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: handle is exclusively owned by MutexGuard.
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn filetime_to_unix_ms(low: u32, high: u32) -> i64 {
    let ticks_100ns = (u64::from(high) << 32) | u64::from(low);
    ticks_100ns
        .saturating_sub(WINDOWS_TO_UNIX_EPOCH_100NS)
        .checked_div(10_000)
        .and_then(|ms| i64::try_from(ms).ok())
        .unwrap_or(0)
}

pub fn current_process_start_unix_ms() -> i64 {
    let (mut created, mut exited, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: GetCurrentProcess returns a pseudo-handle that must not be closed.
    let ok = unsafe {
        GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user)
    };
    if ok.is_ok() {
        filetime_to_unix_ms(created.dwLowDateTime, created.dwHighDateTime)
    } else {
        0
    }
}

pub fn acquire_or_forward(
    initial_command: Option<InstanceCommand>,
) -> Option<(MutexGuard, mpsc::Receiver<InstanceCommand>)> {
    let mutex_wide = to_wide(MUTEX_NAME);
    // SAFETY: mutex_wide is null-terminated UTF-16.
    let handle = unsafe { CreateMutexW(None, false, PCWSTR(mutex_wide.as_ptr())) }.ok()?;
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_exists {
        let msg = initial_command
            .as_ref()
            .map(InstanceCommand::encode)
            .unwrap_or_else(|| "ping\n".to_string());
        let _ = send_command(&msg);
        unsafe {
            let _ = CloseHandle(handle);
        }
        return None;
    }

    let (tx, rx) = mpsc::channel();
    if let Some(cmd) = initial_command {
        let _ = tx.send(cmd);
    }
    std::thread::spawn(move || serve_pipe(tx));
    Some((MutexGuard(handle), rx))
}

fn serve_pipe(tx: mpsc::Sender<InstanceCommand>) {
    let pipe_wide = to_wide(PIPE_NAME);
    loop {
        // SAFETY: pipe_wide is null-terminated UTF-16.
        let pipe = unsafe {
            CreateNamedPipeW(
                PCWSTR(pipe_wide.as_ptr()),
                PIPE_ACCESS_INBOUND,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                PIPE_UNLIMITED_INSTANCES,
                0,
                512,
                0,
                None,
            )
        };
        if pipe == INVALID_HANDLE_VALUE || pipe.is_invalid() {
            std::thread::sleep(std::time::Duration::from_millis(200));
            continue;
        }
        let connected = unsafe { ConnectNamedPipe(pipe, None) }.is_ok();
        if connected {
            let mut buf = [0u8; 256];
            let mut read = 0u32;
            if unsafe { ReadFile(pipe, Some(&mut buf), Some(&mut read), None) }.is_ok()
                && read > 0
                && let Ok(text) = std::str::from_utf8(&buf[..read as usize])
                && let Some(cmd) = InstanceCommand::parse(text)
            {
                let quit = matches!(cmd, InstanceCommand::Quit);
                if tx.send(cmd).is_err() || quit {
                    unsafe {
                        let _ = DisconnectNamedPipe(pipe);
                        let _ = CloseHandle(pipe);
                    }
                    return;
                }
            }
            unsafe {
                let _ = DisconnectNamedPipe(pipe);
            }
        }
        unsafe {
            let _ = CloseHandle(pipe);
        }
    }
}

pub fn send_command(message: &str) -> bool {
    let pipe_wide = to_wide(PIPE_NAME);
    for _ in 0..3 {
        // SAFETY: pipe_wide is null-terminated UTF-16.
        let handle = unsafe {
            CreateFileW(
                PCWSTR(pipe_wide.as_ptr()),
                GENERIC_WRITE.0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                Default::default(),
                None,
            )
        };
        if let Ok(pipe) = handle {
            let bytes = message.as_bytes();
            let mut written = 0u32;
            let ok = unsafe { WriteFile(pipe, Some(bytes), Some(&mut written), None) }.is_ok();
            unsafe {
                let _ = CloseHandle(pipe);
            }
            return ok;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    false
}
