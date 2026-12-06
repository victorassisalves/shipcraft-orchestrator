//! `orq`: the command line entry point. A thin adapter over the core's
//! commands (ADR-004); it holds no behavior of its own.

use orq_adapter_agent::AgentCli;
use orq_adapter_git::GitCli;
use orq_adapter_item_files::ItemFiles;
use orq_adapter_shipcraft::ShipcraftCli;
use orq_core::{GreenPorts, RunPorts};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "orq: usage: orq run <project> <item> [--dry-run] | orq --version";
/// The branch every item starts from in 0.1 (a later item adds `--base`).
const BASE: &str = "main";
/// How long each session (the RED, then the GREEN) may run in 0.1.
const SESSION_TIMEOUT: Duration = Duration::from_secs(60 * 60);

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn run(args: &[String]) -> ExitCode {
    let mut dry_run = false;
    let mut positional = Vec::new();
    for arg in args {
        if arg == "--dry-run" {
            dry_run = true;
        } else if arg.starts_with('-') {
            return usage();
        } else {
            positional.push(arg.as_str());
        }
    }
    let [project, item] = positional[..] else {
        return usage();
    };
    let path = Path::new(project);
    let shipcraft = ShipcraftCli::new(path);
    let items = ItemFiles::new(path);
    if !dry_run {
        let git = GitCli::new(path);
        let agents = AgentCli::new();
        let ports = RunPorts::new(
            &shipcraft, &shipcraft, &shipcraft, &items, &git, &git, &agents,
        );
        let ports = GreenPorts::new(&ports, &git);
        let mut progress = |line: &str| {
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{line}");
            let _ = stdout.flush();
        };
        return match orq_core::run_green(
            project,
            item,
            BASE,
            SESSION_TIMEOUT,
            &ports,
            &mut progress,
        ) {
            Ok(_) => ExitCode::SUCCESS,
            Err(refusal) => {
                eprintln!("{refusal}");
                ExitCode::from(1)
            }
        };
    }
    match orq_core::dry_run(project, item, &shipcraft, &items) {
        Ok(plan) => {
            println!("{plan}");
            ExitCode::SUCCESS
        }
        Err(refusal) => {
            eprintln!("{refusal}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") if args.len() == 1 => {
            println!("orq {}", env!("ORQ_VERSION"));
            ExitCode::SUCCESS
        }
        Some("run") => run(&args[1..]),
        _ => usage(),
    }
}
