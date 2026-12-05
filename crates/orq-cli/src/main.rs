//! `orq`: the command line entry point. A thin adapter over the core's
//! commands (ADR-004); it holds no behavior of its own.

fn main() {
    println!("orq {}", env!("ORQ_VERSION"));
}
