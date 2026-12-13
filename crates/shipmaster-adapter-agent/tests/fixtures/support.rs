//! Test-only fake infrastructure. No sample text is embedded in a script.
use shipmaster_adapter_agent::AgentCli;
use shipmaster_core::{AgentRunner, Phase, Role, SessionEnd, SessionRequest};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

pub const PROMPT: &str = "You are the RED session. Do this phase only.";
pub struct Case {
    pub root: PathBuf,
    pub project: PathBuf,
    pub rec: PathBuf,
}
impl Case {
    pub fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "item005-{name}-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let case = Self {
            project: root.join("project with spaces"),
            rec: root.join("rec"),
            root,
        };
        fs::create_dir_all(&case.project).unwrap();
        fs::create_dir_all(&case.rec).unwrap();
        case
    }
    pub fn text(&self, name: &str) -> String {
        fs::read_to_string(self.rec.join(name)).unwrap()
    }
    pub fn args(&self) -> Vec<String> {
        let n: usize = self.text("argc").trim().parse().unwrap();
        (1..=n).map(|n| self.text(&format!("arg.{n}"))).collect()
    }
    pub fn never_ran(&self) {
        assert!(!self.rec.join("argc").exists(), "fake unexpectedly ran");
    }
    pub fn fake(&self, agent: &str, spec: &Fake<'_>) -> PathBuf {
        fake_at(&self.root, &self.rec, agent, spec)
    }
    pub fn runner(&self, spec: &Fake<'_>) -> AgentCli {
        AgentCli::with_programs(&self.fake("codex", spec), &self.fake("claude", spec))
            .with_environment(&[("PATH", "/usr/bin:/bin")])
    }
    pub fn run(&self, agent: &str, spec: &Fake<'_>) -> SessionEnd {
        end(self.runner(spec).run(&request(
            &role(agent, None, None),
            Phase::Red,
            &self.project,
            PROMPT,
            60,
        )))
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).expect("remove only this case's folder");
    }
}
pub fn quote(path: &Path) -> String {
    format!("'{}'", path.to_str().unwrap().replace('\'', "'\\''"))
}
pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .canonicalize()
        .unwrap()
}
pub struct Fake<'a> {
    pub stdout: &'a [&'a str],
    pub stderr: &'a [&'a str],
    pub message: Option<&'a str>,
    pub extra: &'a str,
    pub code: i32,
}
impl Default for Fake<'_> {
    fn default() -> Self {
        Self {
            stdout: &["codex-red-events.jsonl"],
            stderr: &[],
            message: None,
            extra: "",
            code: 0,
        }
    }
}
pub fn fake_at(root: &Path, rec: &Path, agent: &str, spec: &Fake<'_>) -> PathBuf {
    let mut script = format!(
        r#"#!/bin/sh
rec={}
n=0; for a in "$@"; do n=$((n + 1)); printf '%s' "$a" > "$rec/arg.$n"; done; printf '%s\n' "$n" > "$rec/argc"
pwd -P > "$rec/cwd"
/usr/bin/env > "$rec/env"
printf '%s\n' "$$" > "$rec/pid"
/bin/ps -o pgid= -p $$ > "$rec/pgid"
/bin/cat > "$rec/stdin"
"#,
        quote(rec)
    );
    if agent == "codex" {
        script.push_str("out=\nwhile [ $# -gt 0 ]; do if [ \"$1\" = -o ] && [ $# -gt 1 ]; then out=$2; fi; shift; done\n");
        if let Some(message) = spec.message {
            script.push_str(&format!(
                "/bin/cat {} > \"$out\"\n",
                quote(&fixture(message))
            ));
        }
    }
    for stdout in spec.stdout {
        script.push_str(&format!("/bin/cat {}\n", quote(&fixture(stdout))));
    }
    for stderr in spec.stderr {
        script.push_str(&format!("/bin/cat {} >&2\n", quote(&fixture(stderr))));
    }
    script.push_str(spec.extra);
    script.push_str(&format!("\nexit {}\n", spec.code));
    let program = root.join("bin").join(agent);
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    program
}
pub fn role(agent: &str, model: Option<&str>, effort: Option<&str>) -> Role {
    Role {
        agent: agent.into(),
        model: model.map(str::to_owned),
        effort: effort.map(str::to_owned),
    }
}
pub fn request(
    role: &Role,
    phase: Phase,
    dir: &Path,
    prompt: &str,
    seconds: u64,
) -> SessionRequest {
    SessionRequest::new(role, phase, dir, prompt, Duration::from_secs(seconds))
}
pub fn end(result: Result<SessionEnd, shipmaster_core::ToolError>) -> SessionEnd {
    assert!(
        result.is_ok(),
        "a started session must return Ok: {result:?}"
    );
    result.unwrap()
}
pub fn clean_output_path(args: &[String], project: &Path) {
    let index = args.iter().position(|a| a == "-o").expect("-o argument");
    let out = Path::new(&args[index + 1]);
    assert!(out.is_absolute());
    assert!(!out.starts_with(project));
    let parent = out.parent().unwrap();
    let temporary = std::env::temp_dir();
    assert!(
        parent.starts_with(&temporary) || parent.starts_with(temporary.canonicalize().unwrap())
    );
    assert!(!out.exists());
    assert!(!parent.exists());
}
pub fn normalized(mut args: Vec<String>) -> Vec<String> {
    if let Some(i) = args.iter().position(|a| a == "-o") {
        args[i + 1] = "<output>".into();
    }
    args
}
pub fn counts(end: &SessionEnd) -> [u64; 5] {
    let t = end.tokens();
    [
        t.input(),
        t.cache_read(),
        t.cache_write(),
        t.output(),
        t.reasoning(),
    ]
}
