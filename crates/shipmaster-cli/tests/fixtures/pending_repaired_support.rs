// Real repositories for item 141; external agents and Shipcraft are fakes.
#[path = "run_support.rs"]
#[allow(dead_code)]
mod support;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};
use support::{Case, quote, text};
const BIN: &str = env!(concat!("CARGO_BIN_EXE_", me!()));
const LP: &str = ".shipcraft/locks/4defac81cc18.json";
const BRANCH: &str = "item/901-w";
const AT: &str = "2026-01-05T10:00:00.000Z";
fn start(phase: &str, n: u32, commit: Option<&str>) -> Value {
    let mut row = json!({"v":1,"kind":"start","item":"901","phase":phase,"attempt":n,"agent":"codex","model":null,"effort":null,"at":AT,"pack":"none","red_commit":commit,"lock":LP});
    if phase == "red" && n == 2 {
        row["repair"] = json!({"stash":null});
    }
    row
}
fn end(phase: &str, n: u32, result: &str, commit: Option<&str>) -> Value {
    json!({"v":1,"kind":"end","item":"901","phase":phase,"attempt":n,"at":AT,"result":result,"exit":null,"timed_out":false,"session":null,"tokens":{"input":0,"cache_read":0,"cache_write":0,"output":0,"reasoning":0},"cost_usd":null,"red_commit":commit,"lock":LP})
}
fn output(mut cmd: Command) -> Output {
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let at = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if at.elapsed() > Duration::from_secs(30) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("item 141 command exceeded 30 seconds");
        }
        thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}
fn ok(out: &Output) {
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(out.stderr.is_empty(), "{out:?}");
}
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, p: &Path, result: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let rel = p.strip_prefix(root).unwrap();
        // The log is test instrumentation, outside the product's state.
        if rel == Path::new("calls") {
            return;
        }
        let m = fs::symlink_metadata(p).unwrap();
        let data = if m.is_symlink() {
            fs::read_link(p)
                .unwrap()
                .as_os_str()
                .as_encoded_bytes()
                .to_vec()
        } else if m.is_file() {
            fs::read(p).unwrap()
        } else {
            vec![]
        };
        result.insert(rel.into(), data);
        if m.is_dir() {
            for e in fs::read_dir(p).unwrap() {
                walk(root, &e.unwrap().path(), result);
            }
        }
    }
    let mut result = BTreeMap::new();
    walk(root, root, &mut result);
    result
}
struct Fixture {
    c: Case,
    q: PathBuf,
    checkout: PathBuf,
    item: String,
    own_red: String,
    repair: String,
}
impl Fixture {
    fn new(name: &str, layout: &str, item: &str) -> Self {
        let c = Case::new(&format!("141-{name}"));
        c.init();
        c.write(
            ".shipcraft.toml",
            &include_str!("shipcraft.toml").replace("green = \"claude\"", "green = \"codex\""),
        );
        c.write(item,"# Item 901: w\n\nArea: a\n\n## Frozen interface\n\nKeep the existing public behavior.\n");
        c.write(".shipcraft/briefs/red.md", include_str!("brief-red.md"));
        c.write(".shipcraft/briefs/green.md", include_str!("brief-green.md"));
        c.write("tests/t.rs", "first RED\n");
        c.git(&["add", "--all"]);
        c.git(&["commit", "-m", "baseline"]);
        let checkout = if layout == "old" {
            c.git(&["switch", "-c", BRANCH]);
            c.project.clone()
        } else {
            let w = if layout == "other" {
                c.root.join("another checkout")
            } else {
                PathBuf::from(format!("{}.orq/item-901", c.project.display()))
            };
            c.git(&["worktree", "add", "-b", BRANCH, w.to_str().unwrap()]);
            w
        };
        c.write_at(&checkout, LP, "{\"state\":\"open\",\"redo\":0}\n");
        c.git_ok(&checkout, &["add", "--all"]);
        c.git_ok(&checkout, &["commit", "-m", "first RED"]);
        let first = c.git_ok(&checkout, &["rev-parse", "HEAD"]);
        c.write_at(&checkout, LP, "{\"state\":\"open\",\"redo\":1}\n");
        c.write_at(&checkout, "tests/t.rs", "shipmaster repair\n");
        c.git_ok(&checkout, &["add", "--all"]);
        c.git_ok(&checkout, &["commit", "-m", "shipmaster repair"]);
        let own_red = c.git_ok(&checkout, &["rev-parse", "HEAD"]);
        c.write_at(&checkout, LP, "{\"state\":\"open\",\"redo\":2}\n");
        c.write_at(&checkout, "tests/t.rs", "hand repair\n");
        c.git_ok(&checkout, &["add", "--all"]);
        c.git_ok(&checkout, &["commit", "-m", "hand repair"]);
        let repair = c.git_ok(&checkout, &["rev-parse", "HEAD"]);
        let rows = [
            start("red", 1, None),
            end("red", 1, "ok", Some(&first)),
            start("green", 1, Some(&first)),
            end("green", 1, "wrong_test", None),
            start("red", 2, None),
            end("red", 2, "ok", Some(&own_red)),
            start("green", 2, Some(&own_red)),
            end("green", 2, "wrong_test", None),
        ];
        c.write(
            ".git/orq/journal.jsonl",
            &rows.iter().map(|r| format!("{r}\n")).collect::<String>(),
        );
        fs::create_dir(c.root.join("queues")).unwrap();
        fs::create_dir(c.root.join("tmp")).unwrap();
        fs::write(c.root.join("calls"), "").unwrap();
        let q = c.root.join("queues/q.toml");
        fs::write(
            &q,
            format!(
                "[limits]\nwip = 1\n[projects.p1]\npath = {}\n[queue]\nnow = [\"p1 901\"]\n",
                json!(c.project)
            ),
        )
        .unwrap();
        symlink(
            Path::new(BIN).canonicalize().unwrap(),
            c.root.join("bin/shipmaster"),
        )
        .unwrap();
        let f = Self {
            c,
            q,
            checkout,
            item: item.into(),
            own_red,
            repair,
        };
        f.script("git", &format!("exec {} \"$@\"", quote(&f.c.git_program)));
        f.script(
            "gh",
            &format!(
                "echo 'gh unexpected' >> {}\nexit 97",
                quote(&f.c.root.join("calls"))
            ),
        );
        // Status follows the checkout's lock file; main has none (item fact 11).
        let open = include_str!("status-open-lock.txt").replace("66a3beb6a1da", "4defac81cc18");
        fs::write(f.c.root.join("open-status"), open).unwrap();
        fs::write(f.c.root.join("closed-status"), include_str!("status.txt")).unwrap();
        f.script("shipcraft",&format!("printf '%s\\n' \"shipcraft:$*\" >> {}\n[ \"$1\" = status ] || exit 97\nif [ -f '{LP}' ] && /usr/bin/grep -q '\"state\":\"open\"' '{LP}'; then cat {}; else cat {}; fi",quote(&f.c.root.join("calls")),quote(&f.c.root.join("open-status")),quote(&f.c.root.join("closed-status"))));
        f.script("codex", &format!(
            "printf '%s\\n' \"$(pwd -P)\" >> {}\nlast=\nwhile [ $# -gt 0 ]; do if [ \"$1\" = -o ]; then shift; last=$1; fi; shift; done\n[ -n \"$last\" ] || exit 97\ncat {} > \"$last\"\ncat {}",
            quote(&f.c.root.join("agent-starts")),
            quote(&support::fixture("codex-red-last-message.txt")),
            quote(&support::fixture("codex-red-events.jsonl"))
        ));
        f.script("claude", "exit 97");
        f
    }
    fn script(&self, name: &str, body: &str) {
        let path = self.c.root.join("bin").join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn command(&self, program: &Path, cwd: &Path) -> Command {
        let mut c = self.c.clean_command(program, cwd);
        c.env("PATH", self.c.child_path())
            .env("TMPDIR", self.c.root.join("tmp"))
            .env("LC_ALL", "C");
        c
    }
    fn pending(&self, json: bool) -> Output {
        let mut c = self.command(Path::new(BIN), self.q.parent().unwrap());
        c.arg("pending").arg(&self.q);
        if json {
            c.arg("--json");
        }
        let out = output(c);
        ok(&out);
        out
    }
    fn json(&self) -> Value {
        serde_json::from_slice(&self.pending(true).stdout).unwrap()
    }
    fn printed(&self, command: &str) -> Output {
        let mut c = self.command(Path::new("/bin/sh"), self.q.parent().unwrap());
        c.args(["-c", command]);
        output(c)
    }
    fn run(&self) -> Output {
        let mut c = self.command(Path::new(BIN), &self.c.project);
        c.arg("run").arg(&self.c.project).arg(&self.item);
        output(c)
    }
    fn calls(&self) -> String {
        fs::read_to_string(self.c.root.join("calls")).unwrap()
    }
    fn agent_starts(&self) -> Vec<String> {
        fs::read_to_string(self.c.root.join("agent-starts"))
            .unwrap_or_default()
            .lines()
            .map(String::from)
            .collect()
    }
    fn commit_lock(&self, body: &str) {
        self.c.write_at(&self.checkout, LP, body);
        self.c.git_ok(&self.checkout, &["add", LP]);
        self.c
            .git_ok(&self.checkout, &["commit", "-m", "lock edit"]);
    }
    fn answer(&self, id: &str, choice: &str) -> Output {
        let mut c = self.command(Path::new(BIN), self.q.parent().unwrap());
        c.arg("answer").arg(&self.q).args([id, choice]);
        output(c)
    }
}
fn entry(v: &Value) -> &Value {
    v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["item"] == "901")
        .expect("wrong-test entry")
}
fn next(f: &Fixture) -> String {
    let folder = shipmaster_core::pending_shell_quote(f.checkout.to_str().unwrap());
    format!(
        "commit {}, which changed the lock, is at the head of {BRANCH} and its lock is open; first make sure that no session is working in {folder}; if git -C {folder} status shows changes, set them aside with git -C {folder} stash push --include-untracked; then run the command, which starts a new GREEN session from that commit; it refuses while there are changes, and it does not restore work that was set aside",
        f.repair
    )
}
fn resumed(f: &Fixture, out: &Output) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        text(&out.stdout).contains(&format!(
            "shipmaster: resuming item 901 at green on {BRANCH}\n"
        )),
        "{out:?}"
    );
    assert!(
        text(&out.stderr).contains("the green session changed nothing"),
        "{out:?}"
    );
    assert_eq!(f.agent_starts(), [f.checkout.to_str().unwrap()]);
}
fn unchanged(e: &Value) {
    assert_eq!(e["reason"], "wrong_test");
    assert_eq!(e["action"], "judge_test");
    assert_eq!(e["command"], Value::Null);
    assert_eq!(
        e["next"],
        "decide whether the reported test is wrong; the log says why the GREEN thinks so; if it is, repair it by hand as AGENTS.md says (a new RED session runs shipcraft red --redo on the item's branch); if not, finish the GREEN by hand, or fix the item file and start over on a new branch; shipmaster run does not run this repair again, so no command is given"
    );
}
