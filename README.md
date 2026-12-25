# rustyfiles-prayer

Offline Islamic Prayer Times add-on for the [rustyfiles](https://github.com/gelenmedya/rustyfiles) Dock (declarative Dock Widget IPC v1).

- **Offline calculation:** Uses `adhan` 0.2 (Apache-2.0, zero runtime deps) with all 13 calculation methods, Shafi/Hanafi madhab, high-latitude & polar-circle handling, optional Ramadan +30m Umm al-Qura rule, per-prayer offsets, and Qibla bearing.
- **Zero telemetry:** No network requests; all calculations and English/Arabic city search run locally.
- **Zero idle CPU:** Wall-clock-aligned sleep loop waking at `min(next_prayer, now + 60s heartbeat)` while rustyfiles computes the live countdown locally.
- **Look & feel:** Follows `RUSTYFILES_LOOK` (`look.json`) and targets HyperGlass (`rf-glass`) for the Phase 5 native Win32 + Direct2D/DirectWrite settings window.
- **Settings storage:** Kept outside the add-on folder (`%APPDATA%\rustyfiles-prayer\config.toml` on Windows; `$XDG_CONFIG_HOME/rustyfiles-prayer/config.toml` elsewhere; override with `RUSTYFILES_PRAYER_CONFIG`).

## CLI flags

- `--theme <system|light|dark|black>`
- `--lang <code>`
- `--settings` (opens settings window; forwards to running instance on Windows)
- `--dock-action <slug>` (`refresh` triggers immediate republish)
- `--quit` (stops running instance and removes widget JSON)
- `--uninstall` (stops running instance, removes widget JSON, removes optional Windows Run entry)
- `--once` (publishes widget JSON once and exits)
- `--dump-json` (prints the generated `WidgetFileV1` JSON payload to stdout)

Unknown arguments are ignored quietly per `docs/addons.md`.
