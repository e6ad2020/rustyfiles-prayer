use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct LookGlass {
    pub frost: u8,
    pub tint: u8,
    pub refraction: u8,
    pub saturation: u8,
    pub surface: u8,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct LookColors {
    pub window: Option<String>,
    pub sidebar: Option<String>,
    pub content: Option<String>,
    pub card: Option<String>,
    pub text: Option<String>,
    pub text_secondary: Option<String>,
    pub text_tertiary: Option<String>,
    pub border: Option<String>,
    pub divider: Option<String>,
    pub accent: Option<String>,
    pub accent_text: Option<String>,
    pub hover: Option<String>,
    pub pressed: Option<String>,
    pub selection: Option<String>,
    pub danger: Option<String>,
}

/// Subset of `look.json` v1 documented in `docs/addons.md`; unknown fields are ignored.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct LookFile {
    pub version: u32,
    pub theme: Option<String>,
    pub theme_setting: Option<String>,
    pub language: Option<String>,
    pub accent: Option<String>,
    pub font: Option<String>,
    pub text_percent: Option<u16>,
    pub material: Option<String>,
    pub glass: Option<LookGlass>,
    pub colors: LookColors,
}

/// Resolves `look.json` following `docs/addons.md`:
/// 1. `RUSTYFILES_LOOK` env var
/// 2. `<exe_dir>/../../look.json`
/// 3. `<LOCALAPPDATA>/rustyfiles-addons/look.json`
pub fn resolve_look_path(
    env_look: Option<&Path>,
    exe_path: Option<&Path>,
    local_app_data: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(p) = env_look
        && !p.as_os_str().is_empty()
    {
        return Some(p.to_path_buf());
    }
    if let Some(exe) = exe_path
        && let Some(ver_dir) = exe.parent()
        && let Some(id_dir) = ver_dir.parent()
        && let Some(addons_root) = id_dir.parent()
    {
        return Some(addons_root.join("look.json"));
    }
    if let Some(base) = local_app_data
        && !base.as_os_str().is_empty()
    {
        return Some(base.join("rustyfiles-addons").join("look.json"));
    }
    None
}

pub fn resolve_look_path_from_env() -> Option<PathBuf> {
    let env_look = std::env::var_os("RUSTYFILES_LOOK").map(PathBuf::from);
    let exe_path = std::env::current_exe().ok();
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    resolve_look_path(env_look.as_deref(), exe_path.as_deref(), local_app_data.as_deref())
}

pub fn resolve_addons_root(
    env_look: Option<&Path>,
    exe_path: Option<&Path>,
    local_app_data: Option<&Path>,
) -> Option<PathBuf> {
    let look = resolve_look_path(env_look, exe_path, local_app_data)?;
    look.parent().map(Path::to_path_buf)
}

pub fn resolve_addons_root_from_env() -> Option<PathBuf> {
    let look = resolve_look_path_from_env()?;
    look.parent().map(Path::to_path_buf)
}

pub fn read_look(path: &Path) -> Option<LookFile> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}
