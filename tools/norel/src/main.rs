#![forbid(unsafe_code)]
//! Create independent Norel apps and inspect the pure-Rust component registry & design contracts.

mod commands;

use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use norel_design::{DesignContract, PresetId};

const HELP: &str = "\
norel init <new-directory> [--preset precision] [--layout minimal|workspace|graph|crud] [--name my-app] [--source <norel-checkout>]
norel registry list | search <query> | show <id> | export [path]
norel contract check <norel.toml> | template [--preset precision] [--name my-app]";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Copy)]
enum Layout {
    Minimal,
    Workspace,
    Graph,
    Crud,
}

struct Init {
    layout: Layout,
    dest: PathBuf,
    source: PathBuf,
    name: String,
    preset: PresetId,
}

fn help_requested(args: &[String]) -> bool {
    args.is_empty() || args.iter().any(|a| matches!(a.as_str(), "-h" | "--help"))
}

// Cargo turns hyphens into underscores in crate names. Keep generated workspaces
// portable across platforms, even if they were initially created on Unix.
fn valid_name(name: &str) -> bool {
    const RESERVED: &str = "as async await break const continue crate dyn else enum extern false fn \
        for if impl in let loop match mod move mut pub ref return self Self static struct super \
        trait true type unsafe use where while abstract become box do final gen macro override \
        priv try typeof unsized virtual yield core std alloc proc_macro norel_ui test";
    if !name.starts_with(|c: char| c.is_ascii_alphabetic())
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return false;
    }
    let canonical = name.replace('-', "_");
    let lower = canonical.to_ascii_lowercase();
    !RESERVED
        .split_ascii_whitespace()
        .any(|word| word == canonical)
        && !matches!(
            lower.as_str(),
            "con" | "prn" | "aux" | "nul" | "build" | "deps" | "examples" | "incremental"
        )
        && !matches!(
            lower.as_bytes(),
            [b'c', b'o', b'm', b'1'..=b'9'] | [b'l', b'p', b't', b'1'..=b'9']
        )
}

fn manifest_path(raw: &str) -> String {
    let path = raw.replace('\\', "/");
    if let Some(share) = path.strip_prefix("//?/UNC/") {
        format!("//{share}")
    } else {
        path.strip_prefix("//?/").unwrap_or(&path).to_owned()
    }
}

impl Init {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        if args.next().as_deref() != Some("init") {
            return Err(HELP.into());
        }
        let mut dest = None;
        let mut source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut preset = PresetId::Precision;
        let mut name = None;
        let mut layout = Layout::Minimal;
        while let Some(arg) = args.next() {
            if !arg.starts_with('-') {
                if arg.is_empty() || dest.replace(PathBuf::from(arg)).is_some() {
                    return Err(HELP.into());
                }
                continue;
            }
            let (flag, value) = match arg.split_once('=') {
                Some((flag, val)) if !val.is_empty() => (flag, val.to_owned()),
                Some(_) => return Err(HELP.into()),
                None => {
                    let val = args
                        .next()
                        .filter(|v| !v.is_empty() && !v.starts_with("--"))
                        .ok_or(HELP)?;
                    (arg.as_str(), val)
                }
            };
            match flag {
                "--preset" => preset = PresetId::parse_str(&value).ok_or("Unknown preset")?,
                "--layout" => {
                    layout = match value.as_str() {
                        "minimal" => Layout::Minimal,
                        "workspace" => Layout::Workspace,
                        "graph" => Layout::Graph,
                        "crud" => Layout::Crud,
                        _ => {
                            return Err(
                                "Expected --layout minimal, workspace, graph or crud".into()
                            );
                        }
                    }
                }
                "--source" => source = PathBuf::from(value),
                "--name" => name = Some(value),
                _ => return Err(HELP.into()),
            }
        }
        let dest = dest.ok_or(HELP)?;
        let name = name
            .or_else(|| dest.file_name()?.to_str().map(String::from))
            .ok_or("Missing package name")?;
        if !valid_name(&name) {
            return Err("Use --name with a valid ASCII Cargo package name".into());
        }
        Ok(Self {
            layout,
            dest,
            name,
            source,
            preset,
        })
    }

    fn create(&self) -> Result<()> {
        let source = self.source.canonicalize()?;
        let resolve = |rel: &str| -> Result<String> {
            let path = source.join(rel);
            if !path.join("Cargo.toml").is_file() {
                return Err(format!("Missing {rel} in --source").into());
            }
            let raw = path.to_str().ok_or("Source path requires UTF-8")?;
            Ok(serde_json::to_string(&manifest_path(raw))?)
        };
        let load_tpl = |file: &str, fallback: &str| -> Result<String> {
            let path = source.join("tools/norel/templates").join(file);
            if path.is_file() {
                Ok(fs::read_to_string(path)?)
            } else {
                Ok(fallback.to_owned())
            }
        };
        let manifest = load_tpl("Cargo.toml.in", include_str!("../templates/Cargo.toml.in"))?
            .replace("@NAME@", &self.name)
            .replace("@UI@", &resolve("foundation/norel-ui")?);
        let contract = DesignContract::new(&self.name, self.preset);
        let design = format!(
            "# {}\n\nPreset **{}**. Keep norel.toml as the source of design decisions. \
             Use norel_ui public exports and semantic tokens. Keep business state in the host.\n\n\
             Run cargo run -- --check to validate the contract and cargo run to launch.\n",
            self.name,
            self.preset.slug()
        );
        // Load all template and platform resources from --source before creating the
        // destination directory, so missing files never leave a partial project behind.
        let agents_md = load_tpl("AGENTS.md.in", include_str!("../templates/AGENTS.md.in"))?;
        let main_rs = load_tpl("main.rs.in", include_str!("../templates/main.rs.in"))?;
        let content_rs = match self.layout {
            Layout::Minimal => {
                load_tpl("minimal.rs.in", include_str!("../templates/minimal.rs.in"))?
            }
            Layout::Workspace => load_tpl(
                "workspace.rs.in",
                include_str!("../templates/workspace.rs.in"),
            )?,
            Layout::Graph => load_tpl("graph.rs.in", include_str!("../templates/graph.rs.in"))?,
            Layout::Crud => load_tpl("crud.rs.in", include_str!("../templates/crud.rs.in"))?,
        };
        let build = load_tpl("build.rs.in", include_str!("../templates/build.rs.in"))?;
        let resource = load_tpl(
            "norel-app.manifest.in",
            include_str!("../templates/norel-app.manifest.in"),
        )?;
        // Do not overlay existing projects, even if they appear empty.
        if let Some(parent) = self.dest.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir(&self.dest)?;
        let put = |file: &str, text: &str| fs::write(self.dest.join(file), text);
        fs::create_dir(self.dest.join("src"))?;
        put("Cargo.toml", &manifest)?;
        put("norel.toml", &contract.to_toml())?;
        put("DESIGN.md", &design)?;
        put("AGENTS.md", &agents_md)?;
        put("src/main.rs", &main_rs)?;
        put("src/content.rs", &content_rs)?;
        put("build.rs", &build)?;
        fs::create_dir(self.dest.join("resources"))?;
        put("resources/norel-app.manifest", &resource)?;
        put(".gitignore", "/target/\n")?;
        Ok(())
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if help_requested(&args) {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    let res = match args.first().map(String::as_str) {
        Some("registry") => commands::run_registry(&args[1..]),
        Some("contract") => commands::run_contract(&args[1..]),
        _ => Init::parse(args.into_iter()).and_then(|init| init.create()),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("norel: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_names_and_paths_are_portable() {
        for name in [
            "type", "match", "async", "gen", "Nul", "CON", "com1", "LPT9", "norel-ui", "norel_ui",
            "std", "core", "bad.name",
        ] {
            assert!(!valid_name(name), "{name}");
        }
        for name in ["console", "my-app", "com10", "lpt_data", "workspace"] {
            assert!(valid_name(name), "{name}");
        }
        assert_eq!(
            manifest_path(r"\\?\UNC\server\share\a b"),
            "//server/share/a b"
        );
        assert_eq!(manifest_path(r"\\?\D:\a b"), "D:/a b");
        assert_eq!(manifest_path("/usr/src"), "/usr/src");
        assert!(help_requested(&["init".into(), "--help".into()]));
    }

    #[test]
    fn options_can_precede_the_directory() -> Result<()> {
        let init = Init::parse(
            "init --preset=paper demo --layout=graph --name=demo-graph"
                .split_whitespace()
                .map(String::from),
        )?;
        assert_eq!(init.name, "demo-graph");
        assert_eq!(init.preset, PresetId::Paper);
        assert!(matches!(init.layout, Layout::Graph));
        Ok(())
    }

    #[test]
    fn bare_relative_directory_creates_cleanly() -> Result<()> {
        let scratch = env::temp_dir().join(format!(
            "norel-bare-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir_all(&scratch)?;
        let prev = env::current_dir()?;
        env::set_current_dir(&scratch)?;
        let init = Init::parse(["init", "bare-app"].map(String::from).into_iter())?;
        let created = init.create();
        let _ = env::set_current_dir(&prev);
        let exists = scratch.join("bare-app/Cargo.toml").is_file();
        let _ = fs::remove_dir_all(&scratch);
        created?;
        assert!(exists);
        Ok(())
    }

    #[test]
    fn reject_invalid_package_and_theme_before_writing() {
        for args in [
            "init ../x --name bad.name",
            "init x --preset missing",
            "init x --unknown foo",
            "init x --layout bad",
            "init x y",
            "init --layout graph",
            "init --source --name x",
        ] {
            assert!(Init::parse(args.split_whitespace().map(str::to_owned)).is_err());
        }
    }

    #[test]
    fn generated_project_is_independent_and_never_overwritten() -> Result<()> {
        let dir = env::temp_dir().join(format!(
            "norel-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        let init = Init::parse(
            ["init", "example", "--preset", "paper"]
                .map(String::from)
                .into_iter(),
        )?;
        let init = Init {
            dest: dir.clone(),
            ..init
        };
        init.create()?;
        let manifest = fs::read_to_string(dir.join("Cargo.toml"))?;
        assert!(manifest.contains("[workspace]") && !manifest.contains("[patch.crates-io]"));
        let text = fs::read_to_string(dir.join("norel.toml"))?;
        assert_eq!(
            DesignContract::from_toml(&text)?.theme.preset,
            PresetId::Paper
        );
        let view = fs::read_to_string(dir.join("src/content.rs"))?;
        assert!(!view.contains("NorelWorkspace"));
        assert!(dir.join("resources/norel-app.manifest").is_file());
        assert!(init.create().is_err());
        fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn crud_layout_and_headless_registry_contract_commands_work() -> Result<()> {
        let init = Init::parse(
            "init demo-crud --layout=crud --preset=ceramic"
                .split_whitespace()
                .map(String::from),
        )?;
        assert!(matches!(init.layout, Layout::Crud));
        assert_eq!(init.preset, PresetId::Ceramic);

        commands::run_registry(&["search".into(), "form".into()])?;
        commands::run_registry(&["show".into(), "form-state".into()])?;
        commands::run_contract(&["template".into(), "--preset".into(), "precision".into()])?;
        Ok(())
    }
}
