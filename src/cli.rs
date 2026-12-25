/// Parsed CLI options per `docs/addons.md`. Unknown arguments are ignored quietly.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliOptions {
    pub theme: Option<String>,
    pub lang: Option<String>,
    pub open_settings: bool,
    pub dock_action: Option<String>,
    pub quit: bool,
    pub uninstall: bool,
    pub once: bool,
    pub dump_json: bool,
}

impl CliOptions {
    pub fn from_env() -> Self {
        Self::parse(std::env::args().skip(1))
    }

    pub fn parse<I, S>(args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut opts = Self::default();
        let mut iter = args.into_iter().map(|s| s.as_ref().to_string());
        while let Some(arg) = iter.next() {
            if arg == "--settings" {
                opts.open_settings = true;
            } else if arg == "--quit" {
                opts.quit = true;
            } else if arg == "--uninstall" {
                opts.uninstall = true;
            } else if arg == "--once" {
                opts.once = true;
            } else if arg == "--dump-json" {
                opts.dump_json = true;
            } else if arg == "--theme" {
                if let Some(val) = iter.next() {
                    opts.theme = normalize_non_empty(val);
                }
            } else if let Some(val) = arg.strip_prefix("--theme=") {
                opts.theme = normalize_non_empty(val.to_string());
            } else if arg == "--lang" {
                if let Some(val) = iter.next() {
                    opts.lang = normalize_non_empty(val);
                }
            } else if let Some(val) = arg.strip_prefix("--lang=") {
                opts.lang = normalize_non_empty(val.to_string());
            } else if arg == "--dock-action" {
                if let Some(val) = iter.next() {
                    opts.dock_action = normalize_non_empty(val);
                }
            } else if let Some(val) = arg.strip_prefix("--dock-action=") {
                opts.dock_action = normalize_non_empty(val.to_string());
            }
            // Unknown flags and positional args are ignored quietly per docs/addons.md.
        }
        opts
    }
}

fn normalize_non_empty(val: String) -> Option<String> {
    let trimmed = val.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}
