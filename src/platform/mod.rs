use std::sync::mpsc;

use crate::ipc::publisher::WidgetPublisher;

pub mod autostart;
pub mod geolocation;
pub mod toast;

#[cfg(windows)]
mod windows;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstanceCommand {
    OpenSettings,
    CustomAction(String),
    Quit,
}

impl InstanceCommand {
    pub fn encode(&self) -> String {
        match self {
            InstanceCommand::OpenSettings => "settings\n".to_string(),
            InstanceCommand::CustomAction(slug) => format!("action:{slug}\n"),
            InstanceCommand::Quit => "quit\n".to_string(),
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed == "settings" {
            Some(InstanceCommand::OpenSettings)
        } else if trimmed == "quit" {
            Some(InstanceCommand::Quit)
        } else if let Some(slug) = trimmed.strip_prefix("action:") {
            let slug = slug.trim();
            (!slug.is_empty()).then(|| InstanceCommand::CustomAction(slug.to_string()))
        } else {
            None
        }
    }
}

pub struct InstanceGuard {
    #[cfg(windows)]
    _inner: windows::MutexGuard,
}

pub enum InstanceRole {
    Primary(InstanceGuard, mpsc::Receiver<InstanceCommand>),
    Forwarded,
}

pub fn current_pid() -> u32 {
    std::process::id()
}

pub fn current_process_start_unix_ms() -> i64 {
    #[cfg(windows)]
    {
        windows::current_process_start_unix_ms()
    }
    #[cfg(not(windows))]
    {
        static START_MS: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
        *START_MS.get_or_init(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0)
        })
    }
}

pub fn acquire_or_forward(initial_command: Option<InstanceCommand>) -> InstanceRole {
    #[cfg(windows)]
    {
        match windows::acquire_or_forward(initial_command) {
            Some((guard, rx)) => InstanceRole::Primary(InstanceGuard { _inner: guard }, rx),
            None => InstanceRole::Forwarded,
        }
    }
    #[cfg(not(windows))]
    {
        let (tx, rx) = mpsc::channel();
        if let Some(cmd) = initial_command {
            let _ = tx.send(cmd);
        }
        InstanceRole::Primary(InstanceGuard {}, rx)
    }
}

pub fn send_command_to_running(cmd: &InstanceCommand) -> bool {
    #[cfg(windows)]
    {
        windows::send_command(&cmd.encode())
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
        false
    }
}

pub fn uninstall_cleanup(publisher: Option<&WidgetPublisher>) {
    if let Some(pub_) = publisher {
        pub_.cleanup();
    }
    let _ = autostart::sync_autostart(false);
    toast::unregister_aumid();
}
