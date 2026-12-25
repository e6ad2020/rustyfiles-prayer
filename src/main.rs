#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use jiff::Timestamp;
use rustyfiles_prayer::cli::CliOptions;
use rustyfiles_prayer::config::{Config, config_path};
use rustyfiles_prayer::daemon::{build_now_payload, run_daemon};
use rustyfiles_prayer::ipc::look::{read_look, resolve_addons_root_from_env, resolve_look_path_from_env};
use rustyfiles_prayer::ipc::publisher::WidgetPublisher;
use rustyfiles_prayer::platform::{
    InstanceCommand, InstanceRole, acquire_or_forward, send_command_to_running, uninstall_cleanup,
};
use rustyfiles_prayer::ui::DefaultSettingsHost;

fn main() {
    rustyfiles_prayer::ui::init_dpi_awareness();
    let opts = CliOptions::from_env();

    if opts.dump_json {
        let cfg = config_path().as_deref().map(Config::load_from).unwrap_or_default();
        let look = resolve_look_path_from_env().as_deref().and_then(read_look);
        let (payload, _) = build_now_payload(&cfg, &opts, look.as_ref(), Timestamp::now());
        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            println!("{json}");
        }
        return;
    }

    if opts.once {
        let cfg = config_path().as_deref().map(Config::load_from).unwrap_or_default();
        let look = resolve_look_path_from_env().as_deref().and_then(read_look);
        let Some(addons_root) = resolve_addons_root_from_env() else {
            eprintln!("rustyfiles-prayer: could not resolve rustyfiles addons root");
            return;
        };
        let publisher = WidgetPublisher::from_addons_root(&addons_root);
        let (payload, _) = build_now_payload(&cfg, &opts, look.as_ref(), Timestamp::now());
        if let Err(e) = publisher.publish(&payload) {
            eprintln!("rustyfiles-prayer: failed to publish widget JSON: {e}");
        }
        return;
    }

    if opts.quit {
        let _ = send_command_to_running(&InstanceCommand::Quit);
        return;
    }

    if opts.uninstall {
        if send_command_to_running(&InstanceCommand::Quit) {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        let publisher = resolve_addons_root_from_env().map(|r| WidgetPublisher::from_addons_root(&r));
        uninstall_cleanup(publisher.as_ref());
        return;
    }

    let initial_command = if opts.open_settings {
        Some(InstanceCommand::OpenSettings)
    } else {
        opts.dock_action.clone().map(InstanceCommand::CustomAction)
    };

    match acquire_or_forward(initial_command) {
        InstanceRole::Forwarded => {}
        InstanceRole::Primary(_guard, rx) => {
            let mut settings_host = DefaultSettingsHost::default();
            run_daemon(&opts, rx, &mut settings_host);
        }
    }
}
