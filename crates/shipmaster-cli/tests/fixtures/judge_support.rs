#[allow(dead_code)]
#[path = "run_support.rs"]
mod support;
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use support::{Case, fixture, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
const TEST: &str = "crates/demo/tests/red case.rs";
const BRANCH: &str = "item/002-rounds-and-sha";
const CODE: &str = "crates/demo/src/green.rs";
const NOTE: &str = "PERSON146: obey the item. é\nKeep every locked case.";
struct JudgeFixture {
    c: Case,
    q: PathBuf,
    wt: PathBuf,
}
impl JudgeFixture {
    fn new(name: &str, red_unchanged: bool) -> Self {
        let c = Case::new(&format!("146-{name}"));
        c.init();
        c.write(
            ".shipcraft.toml",
            &include_str!("shipcraft.toml").replace("green = \"claude\"", "green = \"codex\""),
        );
        c.write(
            "docs/items/item-002-rounds-and-sha.md",
            include_str!("item-002-rounds-and-sha.md"),
        );
        c.write(".shipcraft/briefs/red.md", include_str!("brief-red.md"));
        c.write(".shipcraft/briefs/green.md", include_str!("brief-green.md"));
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "baseline"]);
        fs::create_dir_all(c.root.join("queues")).unwrap();
        fs::create_dir_all(c.root.join("tmp")).unwrap();
        let q = c.root.join("queues/q.toml");
        fs::write(
            &q,
            format!(
                "[limits]\nwip = 1\n[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 002\"]\n",
                json!(c.project)
            ),
        )
        .unwrap();
        let wt = PathBuf::from(format!("{}.orq/item-002", c.project.display()));
        let f = Self { c, q, wt };
        f.tools(red_unchanged);
        f
    }
    fn has_case_insensitive_filenames(&self) -> bool {
        use std::os::unix::fs::MetadataExt;
        let lower = self.c.root.join("case-probe");
        let upper = self.c.root.join("CASE-PROBE");
        fs::write(&lower, "case probe").unwrap();
        let original = fs::metadata(&lower).unwrap();
        let alternate = fs::metadata(&upper);
        fs::remove_file(lower).unwrap();
        match alternate {
            Ok(metadata) => {
                metadata.dev() == original.dev() && metadata.ino() == original.ino()
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => panic!("read case probe by uppercase name: {error}"),
        }
    }
    fn tools(&self, red_unchanged: bool) {
        self.script(
            "gh",
            &format!("echo gh >> {}\nexit 97", quote(&self.c.root.join("calls"))),
        );
        self.script("shipcraft",&format!(r#"printf 'shipcraft:%s\n' "$*" >> {calls}
case "$*" in
status) if [ -f '{LOCK}' ] && /usr/bin/grep -q '"state".*"open"' '{LOCK}'; then cat {open}; else cat {closed}; fi ;;
'red --redo')
 cat {redone} > '{LOCK}'
 printf '\n' >> '{LOCK}'
 # Each redo changes bytes while keeping the lock open.
 n=$(cat {redo_count} 2>/dev/null || echo 0); n=$((n+1)); echo "$n" > {redo_count}
 i=0; while [ "$i" -lt "$n" ]; do printf '\n' >> '{LOCK}'; i=$((i+1)); done
 echo 'shipcraft: RED redone at {LOCK}: 2 file(s), 1 case(s), 1 failing: demo::red_case' ;;
red) mkdir -p .shipcraft/locks; cat {lock} > '{LOCK}'; cat {redout} ;;
check) echo 'shipcraft: lock {LOCK} is still open' ;;
'report --json') echo '{{"kind":"meta","first_at":1796501371}}' ;;
*) exit 97 ;;
esac
"#,calls=quote(&self.c.root.join("calls")),open=quote(&fixture("status-open-lock.txt")),closed=quote(&fixture("status.txt")),redone=quote(&fixture("lock-redone.json")),lock=quote(&fixture("lock-open.json")),redout=quote(&fixture("red-stdout.txt")),redo_count=quote(&self.c.root.join("redo-count"))));
        let root = quote(&self.c.root);
        self.script("codex",&format!(r#"root={root}
cat > "$root/router-input"
if /usr/bin/grep -q 'You are the GREEN session.' "$root/router-input"; then exec "$root/bin/green-fake" "$@" < "$root/router-input"; fi
case "$*" in *'You are the GREEN session.'*) exec "$root/bin/green-fake" "$@" < "$root/router-input" ;; esac
n=$(cat "$root/red-count" 2>/dev/null || echo 0); n=$((n+1)); echo "$n" > "$root/red-count"
printf '%s\n' "$@" > "$root/red-$n.argv"
cat "$root/router-input" > "$root/red-$n.input"
git status --porcelain > "$root/red-$n.status"
git rev-parse HEAD > "$root/red-$n.head"
if [ "$n" = 1 ]; then mkdir -p crates/demo/tests; printf 'first RED\n' > '{TEST}'; elif [ ! -f "$root/unchanged" ]; then printf 'repair %s\n' "$n" > '{TEST}'; fi
out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
cat {last} > "$out"
cat {events}
"#,last=quote(&fixture("codex-red-last-message.txt")),events=quote(&fixture("codex-red-events.jsonl"))));
        if red_unchanged {
            fs::write(self.c.root.join("unchanged"), "").unwrap();
        }
        self.script(
            "green-fake",
            &format!(
                r#"root={root}
n=$(cat "$root/green-count" 2>/dev/null || echo 0); n=$((n+1)); echo "$n" > "$root/green-count"
printf '%s\n' "$@" > "$root/green-$n.argv"
cat > "$root/green-$n.input"
git status --porcelain > "$root/green-$n.status"
git rev-parse HEAD > "$root/green-$n.head"
cat '{LOCK}' > "$root/green-$n.lock"
cat '{TEST}' > "$root/green-$n.test"
if [ -f "$root/continue" ]; then
 printf 'new work\n' > extra.rs
 git add extra.rs || exit 97
 git commit -q -m 'feat: verdict GREEN' || exit 97
else
 mkdir -p crates/demo/src
 printf 'GREEN_PRIVATE_%s\n' "$n" > '{CODE}'
 printf '%s' '{{"test":"demo::red_case","reason":"The item says 4."}}' > orq-wrong-test.json
 git add '{CODE}' orq-wrong-test.json || exit 97
fi
out=
while [ $# -gt 0 ]; do if [ "$1" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done
[ -n "$out" ] || exit 97
cat {last} > "$out"
cat {events}
"#,
                last = quote(&fixture("codex-red-last-message.txt")),
                events = quote(&fixture("codex-red-events.jsonl"))
            ),
        );
    }
    fn script(&self, name: &str, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        let p = self.c.root.join("bin").join(name);
        fs::write(
            &p,
            format!(
                "#!/bin/sh\ncase \"$(pwd -P)\" in {}|{}) ;; *) exit 97 ;; esac\n{body}\n",
                quote(&self.c.project),
                quote(&self.wt)
            ),
        )
        .unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut c = self
            .c
            .clean_command(Path::new(BIN), self.q.parent().unwrap());
        c.env("PATH", self.c.child_path())
            .env("TMPDIR", self.c.root.join("tmp"))
            .args(args);
        c
    }
    fn output(&self, args: &[&str]) -> Output {
        bounded(self.command(args))
    }
    fn run(&self) -> Output {
        self.output(&[
            "run",
            self.c.project.to_str().unwrap(),
            "002",
            "--worktree",
            &format!("--queue={}", self.q.display()),
        ])
    }
    fn queue(&self) -> Output {
        self.output(&["queue", self.q.to_str().unwrap(), "--once"])
    }
    fn pending(&self) -> Value {
        let out = self.output(&["pending", self.q.to_str().unwrap(), "--json"]);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn answer(&self, id: &str, choice: &str, note: bool, json: bool) -> Output {
        let mut args = vec!["answer", self.q.to_str().unwrap(), id, choice];
        if note {
            args.push("--note");
        }
        if json {
            args.push("--json");
        }
        let mut cmd = self.command(&args);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd.spawn().unwrap();
        if note {
            child
                .stdin
                .take()
                .unwrap()
                .write_all(NOTE.as_bytes())
                .unwrap();
        } else {
            drop(child.stdin.take());
        }
        finish(&mut child)
    }
    fn saved(&self) -> Vec<Value> {
        fs::read_to_string(format!("{}.orq/answers.jsonl", self.q.display()))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
    fn rows(&self) -> Vec<Value> {
        fs::read_to_string(self.c.project.join(".git/orq/journal.jsonl"))
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.c.root.join(name)).unwrap_or_default()
    }
    fn git(&self, args: &[&str]) -> String {
        self.c.git_ok(&self.wt, args)
    }
    fn stopped(&self, unchanged: bool) {
        let out = self.run();
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(
            text(&out.stderr).contains(if unchanged {
                "repair red session changed nothing"
            } else {
                "after shipmaster's repair"
            }),
            "{out:?}"
        );
        assert_eq!(self.read("red-count").trim(), "2");
        assert_eq!(
            self.read("green-count").trim(),
            if unchanged { "1" } else { "2" }
        );
    }
    fn report_path(&self, k: u32) -> PathBuf {
        self.c
            .project
            .join(format!(".git/orq/items/002/wrong-test/green-{k}.json"))
    }
}
fn bounded(mut cmd: Command) -> Output {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    finish(&mut child)
}
fn finish(child: &mut std::process::Child) -> Output {
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > Duration::from_secs(30) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("item 146 command exceeded 30 seconds");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    use std::io::Read;
    let mut out = vec![];
    let mut err = vec![];
    let mut stdout = stdout;
    let mut stderr = stderr;
    stdout.read_to_end(&mut out).unwrap();
    stderr.read_to_end(&mut err).unwrap();
    Output {
        status: child.wait().unwrap(),
        stdout: out,
        stderr: err,
    }
}
fn entry(v: &Value) -> &Value {
    v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["item"] == "002")
        .unwrap()
}
fn accepts() -> Value {
    json!([{"choice":"test_wrong","note":"optional","to":"agent"},{"choice":"test_right","note":"optional","to":"agent"}])
}
fn take(f: &JudgeFixture, choice: &str, note: bool) -> Value {
    let pending = f.pending();
    let e = entry(&pending);
    assert_eq!(e["accepts"], accepts());
    let out = f.answer(e["id"].as_str().unwrap(), choice, note, false);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty());
    let id = e["id"].as_str().unwrap();
    let body = if choice == "test_wrong" {
        "a new RED session repairs the test, then a new GREEN session goes on"
    } else {
        "a new GREEN session goes on with the test as it is"
    };
    let suffix = if note {
        format!(
            "; its note of {} bytes goes to the next session of the item",
            NOTE.len()
        )
    } else {
        String::new()
    };
    assert_eq!(
        text(&out.stdout),
        format!(
            "shipmaster: answered {id} with {choice}; shipmaster queue starts the item once: {body}{suffix}\n"
        )
    );
    let a = f.saved().pop().unwrap();
    assert_eq!(a["v"], 2);
    assert_eq!(a["choice"], choice);
    let digest = a["judged"].as_str().unwrap();
    assert_eq!(digest.len(), 64);
    assert!(
        digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    assert_eq!(a["note"], if note { json!(NOTE) } else { Value::Null });
    a
}
