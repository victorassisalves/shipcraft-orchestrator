//! `orq`: the command line entry point. A thin adapter over the core's
//! commands (ADR-004); it holds no behavior of its own.

fn main() {
    if std::env::args().skip(1).collect::<Vec<_>>() == ["--version"] {
        println!("orq {}", env!("ORQ_VERSION"));
    } else {
        eprintln!("orq: usage: orq run <project> <item> --dry-run");
        std::process::exit(2);
    }
}
