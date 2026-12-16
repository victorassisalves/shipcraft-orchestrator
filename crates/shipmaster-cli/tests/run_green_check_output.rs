include!("fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use support::*;
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const ITEM: &str = "docs/items/item-002-rounds-and-sha.md";
const BRANCH: &str = "item/002-rounds-and-sha";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn record(c: &Case, name: &str) -> String {
    format!(
        "printf '%s\\n' \"$@\" >> {}\n",
        quote(&c.root.join(format!("{name}.calls")))
    )
}
fn agent_record(c: &Case, name: &str) -> String {
    format!(
        "{}printf 'run\\n' >> {}\n",
        record(c, name),
        quote(&c.root.join(format!("{name}.runs")))
    )
}
fn git_guard(c: &Case) -> String {
    format!(
        "[ \"$(git rev-parse --show-toplevel)\" = {} ] || exit 97\n",
        quote(&c.project)
    )
}
fn codex_result() -> String {
    format!(
        r#"out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
/bin/cat {} > "$out"
/bin/cat {}
exit 0
"#,
        quote(&fixture("codex-red-last-message.txt")),
        quote(&fixture("codex-red-events.jsonl"))
    )
}
fn green_file() -> &'static str {
    "mkdir -p 'crates/demo/src'\nprintf 'GREEN code\\n' > 'crates/demo/src/green.rs'\n"
}
fn prepare(c: &Case, kind: &str) {
    c.init();
    c.script("gh", &format!("{}exit 97\n", record(c, "gh")));
    let config = include_str!("fixtures/shipcraft.toml");
    let config = if kind == "codex" {
        config
            .lines()
            .map(|l| {
                if l.starts_with("green = ") {
                    "green = { agent = \"codex\", model = \"gpt-6.1-sol\", effort = \"medium\" }"
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        config.into()
    };
    c.write(".shipcraft.toml", &config);
    c.write(ITEM, include_str!("fixtures/item-002-rounds-and-sha.md"));
    c.write(
        ".shipcraft/briefs/red.md",
        include_str!("fixtures/brief-red.md"),
    );
    c.write(
        ".shipcraft/briefs/green.md",
        include_str!("fixtures/brief-green.md"),
    );
    c.write(".gitignore", "ignored/\n");
    c.git(&["add", "--all"]);
    c.git(&["commit", "-m", "baseline"]);
    c.script(
        "shipcraft",
        &format!(
            r#"{}case "$1" in
status)
  if [ -f '{}' ] && /usr/bin/cmp -s '{}' {}; then /bin/cat {}; else /bin/cat {}; fi ;;
red)
  mkdir -p '.shipcraft/locks'
  /bin/cp {} '{}'
  /bin/cat {}
  /bin/cat {} >&2 ;;
check)
  printf 'shipcraft: running the suite ()\n' >&2
  if [ -f {check_err} ]; then /bin/cat {check_err} >&2; fi
  if [ -f {check_code} ]; then exit 2; fi
  if [ -f {check_out} ]; then /bin/cat {check_out}; else /bin/cp {closed_lock} '{LOCK}' && git add -- '{LOCK}' && printf '%s\n' 'shipcraft: all locked cases pass; lock {LOCK} closes in this commit.'; fi ;;
*) exit 97 ;;
esac
"#,
            record(c, "shipcraft"),
            LOCK,
            LOCK,
            quote(&fixture("lock-open.json")),
            quote(&fixture("status-open-lock.txt")),
            quote(&fixture("status.txt")),
            quote(&fixture("lock-open.json")),
            LOCK,
            quote(&fixture("red-stdout.txt")),
            quote(&fixture("red-stderr.txt")),
            check_err = quote(&c.root.join("check.err")),
            check_code = quote(&c.root.join("check.code")),
            check_out = quote(&c.root.join("check.out")),
            closed_lock = quote(&fixture("lock-closed.json")),
        ),
    );
    let codex_green = if kind == "codex" {
        format!("{}{}", green_file(), codex_result())
    } else {
        "exit 97\n".into()
    };
    c.script(
        "codex",
        &format!(
            r#"{}{}case "$*" in
*'You are the GREEN session.'*)
{};;
esac
mkdir -p 'crates/demo/tests'
printf 'RED test\n' > 'crates/demo/tests/red case.rs'
{}
"#,
            git_guard(c),
            agent_record(c, "codex"),
            codex_green,
            codex_result()
        ),
    );
    let mut claude = agent_record(c, "claude");
    if kind == "codex" {
        claude.push_str("exit 97\n");
    } else {
        claude = format!("{}{}", git_guard(c), claude);
        if kind != "nothing" {
            claude.push_str(green_file());
            claude.push_str("git add --all || exit 97\ngit commit -q -m 'feat: GREEN by the fake claude' || exit 97\n");
            if kind == "closed" {
                claude.push_str(&format!("/bin/cp {} '{}'\ngit add -- '{}' || exit 97\ngit commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97\n",quote(&fixture("lock-closed.json")),LOCK,LOCK));
            }
        }
        claude.push_str(&format!(
            "/bin/cat {}\nexit 0\n",
            quote(&fixture("claude-green-result.json"))
        ));
    }
    c.script("claude", &claude);
    if kind == "codex" {
        let hook = c.root.join("hooks/post-commit");
        fs::write(
            &hook,
            format!(
                r#"#!/bin/sh
[ "$(pwd -P)" = {} ] || exit 97
{}[ "$(git log -1 --format=%s)" = 'feat: GREEN for item 002' ] || exit 0
/usr/bin/cmp -s '{}' {} || exit 0
/bin/cp {} '{}' || exit 97
git add -- '{}' || exit 97
git commit -q -m 'chore(shipcraft): close lock 66a3beb6a1da' || exit 97
"#,
                quote(&c.project),
                git_guard(c),
                LOCK,
                quote(&fixture("lock-open.json")),
                quote(&fixture("lock-closed.json")),
                LOCK,
                LOCK
            ),
        )
        .unwrap();
        fs::set_permissions(hook, fs::Permissions::from_mode(0o755)).unwrap();
    }
}
fn red_lines() -> Vec<String> {
    vec![
        concat!(
            me!(),
            ": item 002: CI and review rounds, tied to the commit SHA (0.1 Pilot)"
        )
        .into(),
        format!("{me}: branch {BRANCH} created from main", me = me!()),
        concat!(me!(), ": red started: codex (gpt-6.1-sol, effort medium)").into(),
        concat!(me!(), ": red ended: exit 0").into(),
        format!("{me}: shipcraft red: locked {LOCK}", me = me!()),
        concat!(me!(), ": commit: test: RED for item 002").into(),
        format!("{me}: red committed: lock {LOCK}", me = me!()),
    ]
}
fn hook(c: &Case) {
    let p = c.root.join("hooks/commit-msg");
    fs::write(
        &p,
        format!(
            "#!/bin/sh\n/usr/bin/head -n 1 \"$1\" >> {}\nexit 0\n",
            quote(&c.root.join("hook.calls"))
        ),
    )
    .unwrap();
    fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
}
fn clean(c: &Case) {
    assert!(
        c.git(&["status", "--porcelain=v1", "--untracked-files=all"])
            .is_empty()
    );
}
// The seven lines decoded from the recorded Claude result, deliberately not believed.
fn final_lines() -> Vec<String> {
    vec![concat!(me!(), ": green final message:").into(),
    concat!(me!(), ": > The GREEN for item 900 is committed, and its lock is closed.").into(),
    concat!(me!(), ": >").into(),
    concat!(me!(), ": > I changed only `crates/orq-core/src/lib.rs`: `gate_echo(x)` now returns `x.saturating_add(1)`, so `gate_echo(255)` stays 255. `cargo nextest run -p orq-core` passed 44 of 44 tests. The commit hook then ran all 52 locked cases, and they all passed.").into(),
    concat!(me!(), ": >").into(),
    concat!(me!(), ": > There are two commits. `6b8aa31` is the GREEN commit (`feat(core): gate_echo for item 900`). The post-commit hook added `041569d` on top of it to close `.shipcraft/locks/66a3beb6a1da.json`, and that is where the branch now points.").into(),
    concat!(me!(), ": >").into(),
    concat!(me!(), ": > 6b8aa31 (lock closed in 041569d, now HEAD) — shipcraft: open locks: none").into()]
}

#[test]
fn the_log_names_the_case_that_fails_outside() {
    for error in [false, true] {
        let c = Case::new(if error { "139-error" } else { "139-output" });
        prepare(&c, "open");
        hook(&c);
        fs::write(
            c.root.join("check.out"),
            format!("shipcraft: locked cases still fail; lock {LOCK} stays open.\n"),
        )
        .unwrap();
        fs::write(c.root.join("check.err"),"FAIL auth::login_works\nhttps://user:hunter2@host/path\nauth: password: hunter2\nzz-explicit-value-139\nzz-second-line-139\n").unwrap();
        if error {
            fs::write(c.root.join("check.code"), "2").unwrap();
        }
        let out = c
            .clean_command(Path::new(BIN), &c.project)
            .env("PATH", c.child_path())
            .env("SERVICE_API_TOKEN", "zz-explicit-value-139")
            .env(
                "SERVICE_PRIVATE_KEY",
                "zz-first-line-139\nzz-second-line-139",
            )
            .args(["run", c.project.to_str().unwrap(), "002"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let stdout = text(&out.stdout);
        let stderr = text(&out.stderr);
        assert!(
            stdout.contains(concat!(me!(), ": green ended: exit 0")),
            "GREEN did not reach the check: {stderr}"
        );
        for secret in ["hunter2", "zz-explicit-value-139", "zz-second-line-139"] {
            assert!(
                !stdout.contains(secret),
                "stdout exposed {secret}: {stdout}"
            );
            assert!(
                !stderr.contains(secret),
                "stderr exposed {secret}: {stderr}"
            );
        }
        assert_eq!(stderr.lines().count(), 3, "{stderr}");
        if !error {
            let mut p = red_lines();
            p.extend([
                concat!(me!(), ": green started: claude").into(),
                concat!(me!(), ": green ended: exit 0").into(),
                concat!(me!(), ": outside the session, shipcraft check printed:").into(),
                concat!(me!(), ": > FAIL auth::login_works").into(),
                concat!(me!(), ": > https://[masked]@host/path").into(),
                concat!(me!(), ": > auth: [masked] [masked]").into(),
                concat!(me!(), ": > [masked]").into(),
                concat!(me!(), ": > [masked]").into(),
            ]);
            p.extend(final_lines());
            assert_eq!(stdout, format!("{}\n", p.join("\n")), "{stderr}");
            let e: Vec<_> = stderr.lines().collect();
            assert_eq!(
                e[0],
                format!(
                    "{} refused: lock {LOCK} is still open after the green commit",
                    me!()
                )
            );
            assert_eq!(
                e[1],
                format!(
                    "Why: Shipcraft's commit hook keeps a lock open while one of its locked cases fails; shipcraft check outside the session: locked cases still fail; lock {LOCK} stays open; the run's lines above show the end of what it printed"
                )
            );
            assert!(e[2].starts_with("Next: "));
        }
        assert_eq!(c.git(&["rev-list", "--count", "main..HEAD"]), "2");
        assert_eq!(
            fs::read(c.project.join(LOCK)).unwrap(),
            fs::read(fixture("lock-open.json")).unwrap()
        );
        assert_eq!(
            fs::read_to_string(c.root.join("shipcraft.calls"))
                .unwrap()
                .lines()
                .filter(|s| *s == "check")
                .count(),
            1
        );
        assert!(
            !fs::read_to_string(c.root.join("hook.calls"))
                .unwrap()
                .contains("chore(shipcraft)")
        );
        clean(&c);
    }
}
