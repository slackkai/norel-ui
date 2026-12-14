//! Headless `norel registry` and `norel contract` subcommands (pure Rust, zero GUI).

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use norel_design::{ComponentRegistry, DesignContract, PlatformCapabilities, PresetId};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(crate) const REGISTRY_HELP: &str = "\
norel registry list
norel registry search <query>
norel registry show <component-id>
norel registry export [output.json]";

pub(crate) const CONTRACT_HELP: &str = "\
norel contract check <norel.toml>
norel contract template [--preset precision] [--name my-app]";

pub(crate) fn run_registry(args: &[String]) -> Result<()> {
    let reg = ComponentRegistry::builtin();
    match args.first().map(String::as_str) {
        None | Some("list") => {
            for e in &reg.components {
                println!(
                    "{:<24} {:<15} {:<28} {}",
                    e.id,
                    e.category.slug(),
                    e.name,
                    e.summary
                );
            }
            println!("\nTotal: {} components", reg.len());
            Ok(())
        }
        Some("search") => {
            let query = args.get(1..).map(|s| s.join(" ")).unwrap_or_default();
            let hits = reg.search(&query);
            for e in &hits {
                println!("{:<24} {:<15} {}", e.id, e.name, e.summary);
            }
            println!("\nMatched: {} / {}", hits.len(), reg.len());
            Ok(())
        }
        Some("show") => {
            let id = args.get(1).ok_or(REGISTRY_HELP)?;
            let entry = reg
                .find(id)
                .ok_or_else(|| format!("unknown component id `{id}`"))?;
            println!("{}", entry.to_json_pretty()?);
            Ok(())
        }
        Some("export") => {
            let json = reg.to_json_pretty()?;
            if let Some(path) = args.get(1) {
                let out = PathBuf::from(path);
                if let Some(parent) = out.parent()
                    && !parent.as_os_str().is_empty()
                {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&out, json)?;
                println!("Exported {} components to {}", reg.len(), out.display());
            } else {
                println!("{json}");
            }
            Ok(())
        }
        _ => Err(REGISTRY_HELP.into()),
    }
}

pub(crate) fn run_contract(args: &[String]) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("check") => {
            let path = args.get(1).ok_or(CONTRACT_HELP)?;
            let raw = fs::read_to_string(path)?;
            let contract = DesignContract::from_toml(&raw)?;
            let report = contract.validate(PlatformCapabilities::detect_baseline());
            println!("{} / {}", contract.project.name, report.badge());
            for diag in &report.diagnostics {
                println!("  [{}] {}: {}", diag.code, diag.field, diag.message);
            }
            if !report.passed() {
                return Err(format!("contract validation failed ({})", report.badge()).into());
            }
            Ok(())
        }
        Some("template") => {
            let mut preset = PresetId::Precision;
            let mut name = String::from("my-norel-app");
            let mut it = args.iter().skip(1);
            while let Some(arg) = it.next() {
                match arg.as_str() {
                    "--preset" => {
                        let val = it.next().ok_or(CONTRACT_HELP)?;
                        preset = PresetId::parse_str(val).ok_or("Unknown preset")?;
                    }
                    "--name" => {
                        name = it.next().ok_or(CONTRACT_HELP)?.clone();
                    }
                    _ => return Err(CONTRACT_HELP.into()),
                }
            }
            print!("{}", DesignContract::new(name, preset).to_toml());
            Ok(())
        }
        _ => Err(CONTRACT_HELP.into()),
    }
}
