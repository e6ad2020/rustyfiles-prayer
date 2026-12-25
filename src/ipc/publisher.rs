use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::config::APP_ID;
use crate::ipc::widget::WidgetFileV1;

pub const WIDGETS_SUBDIR: &str = "dock-widgets";
const RETRY_DELAY: Duration = Duration::from_millis(15);
const MAX_RENAME_ATTEMPTS: usize = 3;

pub struct WidgetPublisher {
    target_path: PathBuf,
    tmp_path: PathBuf,
}

impl WidgetPublisher {
    pub fn from_addons_root(addons_root: &Path) -> Self {
        let dir = addons_root.join(WIDGETS_SUBDIR);
        let target_path = dir.join(format!("{APP_ID}.json"));
        let tmp_path = dir.join(format!("{APP_ID}.json.tmp"));
        Self { target_path, tmp_path }
    }

    pub fn target_path(&self) -> &Path {
        &self.target_path
    }

    pub fn tmp_path(&self) -> &Path {
        &self.tmp_path
    }

    /// Writes `<addons_root>/dock-widgets/rustyfiles-prayer.json` atomically via `.tmp` -> rename.
    pub fn publish(&self, payload: &WidgetFileV1) -> io::Result<()> {
        if let Some(dir) = self.target_path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let bytes = serde_json::to_vec(payload)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        {
            let mut file = std::fs::File::create(&self.tmp_path)?;
            file.write_all(&bytes)?;
            file.flush()?;
        }
        for attempt in 0..MAX_RENAME_ATTEMPTS {
            match std::fs::rename(&self.tmp_path, &self.target_path) {
                Ok(()) => return Ok(()),
                Err(e) if attempt + 1 < MAX_RENAME_ATTEMPTS && is_transient_share_error(&e) => {
                    std::thread::sleep(RETRY_DELAY);
                }
                Err(e) => {
                    let _ = std::fs::remove_file(&self.tmp_path);
                    return Err(e);
                }
            }
        }
        Ok(())
    }

    /// Removes the published widget JSON and any stray temp file.
    pub fn cleanup(&self) {
        let _ = std::fs::remove_file(&self.target_path);
        let _ = std::fs::remove_file(&self.tmp_path);
    }
}

fn is_transient_share_error(e: &io::Error) -> bool {
    matches!(e.kind(), io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock)
        || matches!(e.raw_os_error(), Some(5 | 32 | 33))
}
