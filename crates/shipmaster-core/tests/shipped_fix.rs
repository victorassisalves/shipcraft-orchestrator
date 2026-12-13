include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
use std::path::PathBuf;

const TAG: &str = "v0.1.0";
const AT: &str = "2026-12-08T10:00-03:00";
const CMD: &str = "shipcraft red --fix --reported-at 2026-12-08T10:00-03:00 --fixes-release v0.1.0";
fn fix() -> ShippedFix {
    ShippedFix::new(ReleaseTag::parse(TAG), ReportedAt::parse(AT))
}
fn line(cmd: &str) -> String {
    format!(
        "This item fixes behavior a release already shipped, so its lock must record that: lock it with exactly `{cmd}`, never with plain `shipcraft red`, or leave the tests and stubs uncommitted with no lock, and {me} runs that command and commits them. If Shipcraft refuses that command, do not change its arguments or the item file: leave the tests and stubs uncommitted with no lock, and say why.",
        me = me!()
    )
}

const PATH: &str = "docs/items/item-002-rounds-and-sha.md";
const LOCK: &str = ".shipcraft/locks/66a3beb6a1da.json";
fn spec() -> ItemSpec {
    ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))
}
#[test] // 1
fn release_tag_shape_and_byte_boundaries() {
    for text in [
        "v0.1.0",
        "shipcraft-orchestrator-v0.2.0",
        "1.0",
        "a",
        "V2.25.0+build.1",
        "rel_2026.12",
        "lock",
        "v1.locks",
        &"a".repeat(100),
    ] {
        assert_eq!(
            ReleaseTag::parse(text).as_ref().map(ReleaseTag::as_str),
            Some(text),
            "{text:?}"
        );
    }
    for text in [
        "",
        "-v1",
        ".v1",
        "_v1",
        "+v1",
        "v1..2",
        "v1.",
        "v1.lock",
        "v 1",
        " v1",
        "v1 ",
        "v1/2",
        "v1~1",
        "v1:2",
        "v1^",
        "v1*",
        "v1@2",
        "v1\\2",
        "v1?",
        "v1[2",
        "v1,2",
        "v1=2",
        "v1#2",
        "é1",
        "v1\n",
        &"a".repeat(101),
    ] {
        assert_eq!(ReleaseTag::parse(text), None, "{text:?}");
    }
}
#[test] // 2
fn report_time_matches_measured_shipcraft_grammar() {
    for text in [
        "2026-10-31T00:36-03:00",
        "2026-10-31T00:36:00-03:00",
        "2026-10-31T03:36Z",
        "2026-10-31T03:36:00Z",
        "2026-10-31T00:36+14:00",
        "2026-10-31T00:36+15:00",
        "2026-10-31T00:36+23:59",
        "2026-10-31T00:36-00:00",
        "2026-10-31T00:36:00+00:00",
        "2024-02-29T00:00Z",
        "2000-02-29T00:00Z",
        "2026-04-30T00:00Z",
        "2026-06-30T00:00Z",
        "2026-01-31T00:00Z",
        "2026-03-31T00:00Z",
        "2026-05-31T00:00Z",
        "2026-07-31T00:00Z",
        "2026-08-31T00:00Z",
        "2026-10-31T00:00Z",
        "2026-12-31T00:00Z",
        "2026-12-31T23:59:59Z",
        "2026-12-31T00:00:59Z",
        "0000-01-01T00:00Z",
        "9999-12-31T23:59Z",
        "2099-01-01T00:00Z",
        "1969-01-01T00:00Z",
    ] {
        assert_eq!(
            ReportedAt::parse(text).as_ref().map(ReportedAt::as_str),
            Some(text),
            "{text:?}"
        );
    }
    for text in [
        "2026-10-31T00:36",
        "2026-10-31",
        "2026-10-31 00:36-03:00",
        "2026-10-31T00:36:00.123-03:00",
        "2026-13-31T00:36-03:00",
        "2026-02-30T00:36-03:00",
        "2026-02-29T00:00Z",
        "1900-02-29T00:00Z",
        "2100-02-29T00:00Z",
        "2026-04-31T00:00Z",
        "2026-06-31T00:00Z",
        "2026-09-31T00:00Z",
        "2026-11-31T00:00Z",
        "2026-00-10T00:00Z",
        "2026-01-00T00:00Z",
        "2026-10-31T25:36-03:00",
        "2026-10-31T24:00Z",
        "2026-12-31T00:60Z",
        "2026-10-31T00:36:60-03:00",
        "2026-10-31T00:36+24:00",
        "2026-10-31T00:36+03:60",
        "2026-10-31T00:36+0300",
        "2026-10-31T00:36-03",
        "2026-10-31t00:36-03:00",
        "2026-10-31T00:36z",
        "2026-1-31T00:00Z",
        "2026-10-31T0:36Z",
        "2026-10-31T00:36:0Z",
        "2026-10-31T00:36+3:00",
        "2026-10-31T00:36+03:0",
        "+2026-10-31T00:36Z",
        "+026-10-31T00:36Z",
        "2026-+1-31T00:36Z",
        "2026-10-+1T00:36Z",
        "2026-10-31T+1:36Z",
        "2026-10-31T00:+6Z",
        "2026-10-31T00:36:+0Z",
        "2026-10-31T00:36-+3:00",
        " 2026-10-31T00:36Z",
        "2026-10-31T00:36Z ",
        "2026-10-31T00:36Z\n",
        "",
    ] {
        assert_eq!(ReportedAt::parse(text), None, "{text:?}");
    }
}

struct Bare;
impl ShipcraftRed for Bare {
    fn red(&self) -> Result<String, ToolError> {
        unimplemented!()
    }
}
struct NoTags;
impl VcsRead for NoTags {
    fn root(&self) -> Result<PathBuf, ToolError> {
        unimplemented!()
    }
    fn current_branch(&self) -> Result<String, ToolError> {
        unimplemented!()
    }
    fn branch_exists(&self, _name: &str) -> Result<bool, ToolError> {
        unimplemented!()
    }
    fn changed_paths(&self) -> Result<Vec<String>, ToolError> {
        unimplemented!()
    }
    fn changed_since(&self, _base: &str) -> Result<Vec<String>, ToolError> {
        unimplemented!()
    }
    fn is_committed(&self, _path: &str) -> Result<bool, ToolError> {
        unimplemented!()
    }
}
#[test] // 3
fn fix_arguments_metadata_and_additive_port_defaults() {
    for (release, at, args) in [
        (
            Some(TAG),
            Some(AT),
            vec!["--fix", "--reported-at", AT, "--fixes-release", TAG],
        ),
        (Some(TAG), None, vec!["--fix", "--fixes-release", TAG]),
        (None, Some(AT), vec!["--fix", "--reported-at", AT]),
        (None, None, vec!["--fix"]),
    ] {
        let f = ShippedFix::new(
            release.and_then(ReleaseTag::parse),
            at.and_then(ReportedAt::parse),
        );
        assert_eq!(f.red_args(), args);
        assert_eq!(f.to_string(), format!("shipcraft red {}", args.join(" ")));
    }
    assert_eq!(fix().to_string(), CMD);
    assert_eq!(fix().release(), ReleaseTag::parse(TAG).as_ref());
    assert_eq!(fix().reported_at(), ReportedAt::parse(AT).as_ref());
    let plain = spec();
    assert_eq!(plain.shipped_fix(), None);
    let fixed = plain.clone().with_shipped_fix(fix());
    assert_eq!(fixed.shipped_fix(), Some(&fix()));
    assert_ne!(fixed, plain);
    assert_eq!(
        fixed
            .with_shipped_fix(ShippedFix::new(None, None))
            .shipped_fix(),
        Some(&ShippedFix::new(None, None))
    );
    assert_eq!(
        Bare.red_fix(&fix()),
        Err(ToolError::Failed {
            what: "shipcraft red --fix".into(),
            detail: "this ShipcraftRed port does not run shipcraft red --fix".into()
        })
    );
    assert_eq!(
        NoTags.tag_exists(TAG),
        Err(ToolError::Failed {
            what: "git show-ref".into(),
            detail: "this VcsRead port does not read tags".into()
        })
    );
}
fn insert_line(plain: &str, cmd: &str) -> String {
    plain.replacen(
        "Environment variables (names only): ",
        &format!("{}\n\nEnvironment variables (names only): ", line(cmd)),
        1,
    )
}
#[test] // 4
fn only_initial_red_prompt_gets_exact_fix_instruction() {
    let plain = spec();
    let prompt = |s: &ItemSpec, phase| {
        PhasePrompt::new(phase, "brief", s, PATH)
            .with_env_names(&["B", "A"])
            .to_string()
    };
    let base = prompt(&plain, Phase::Red);
    assert!(!base.contains("shipped"));
    for (f, cmd) in [
        (fix(), CMD),
        (ShippedFix::new(None, None), "shipcraft red --fix"),
    ] {
        let fixed = plain.clone().with_shipped_fix(f);
        assert_eq!(prompt(&fixed, Phase::Red), insert_line(&base, cmd));
        assert_eq!(prompt(&fixed, Phase::Green), prompt(&plain, Phase::Green));
    }
}
fn ci() -> FixEvidence {
    FixEvidence::ci(
        Sha::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
        &CommitStatus::new(
            "shipcraft/ci",
            StatusState::Failure,
            "on this machine: shipcraft ci failed (exit code 1)",
        ),
        &CiRecord::new(
            "suite-red",
            "the suite fails at HEAD and there is no open cycle",
            &["t::a", "t::b"],
            "/w/.git/shipcraft/output/ci.log",
        ),
    )
}

fn pack(kind: PackKind, s: &ItemSpec) -> Pack {
    Pack::new(kind, s, PATH)
        .with_rules("r")
        .with_blueprint("b")
        .with_brief("brief")
        .with_env_names(&["A"])
}
#[test] // 5
fn red_pack_instruction_is_attempt_only_and_other_kinds_unchanged() {
    let plain = spec();
    let fixed = plain.clone().with_shipped_fix(fix());
    let a = pack(PackKind::Red, &plain);
    let b = pack(PackKind::Red, &fixed);
    assert_eq!(a.prefix(), b.prefix());
    assert_eq!(b.text(), insert_line(&a.text(), CMD));
    assert_ne!(a.version(), b.version());
    let repair = |s: &ItemSpec| {
        pack(PackKind::Red, s)
            .with_green_report("Test: t::b\nThe item says 4.")
            .with_repair(LOCK, None)
    };
    assert_eq!(repair(&plain).text(), repair(&fixed).text());
    for kind in [PackKind::Green, PackKind::Mechanical, PackKind::Fix] {
        let other = |s: &ItemSpec| {
            let p = pack(kind, s);
            match kind {
                PackKind::Green => p.with_red(LOCK, None),
                PackKind::Fix => p.with_fix(&ci(), 1, 2),
                _ => p,
            }
        };
        assert_eq!(other(&plain).text(), other(&fixed).text());
    }
}
struct PlanFake(ItemSpec);
impl ShipcraftRead for PlanFake {
    fn roles(&self) -> Result<Option<Roles>, ToolError> {
        Ok(Some(Roles {
            red: Some(Role {
                agent: "codex".into(),
                model: Some("gpt-6.1-sol".into()),
                effort: Some("medium".into()),
            }),
            green: Some(Role {
                agent: "claude".into(),
                model: None,
                effort: None,
            }),
            review: None,
        }))
    }
    fn status(&self) -> Result<ProjectStatus, ToolError> {
        Ok(ProjectStatus::new("main", &[]))
    }
}
impl ItemSource for PlanFake {
    fn load(&self, id: &str) -> Result<ItemSpec, ItemError> {
        assert_eq!(id, "002");
        Ok(self.0.clone())
    }
}
#[test] // 6
fn plan_adds_fix_command_only_on_behavior_lane() {
    let plan = |s| {
        let f = PlanFake(s);
        dry_run("project", "002", &f, &f).unwrap().to_string()
    };
    let plain = plan(spec());
    assert!(!plain.contains("shipped"));
    assert_eq!(
        plan(spec().with_shipped_fix(fix())),
        plain.replacen(
            concat!(me!(), ": lane behavior\n"),
            &format!(
                "{me}: lane behavior\n{me}: fixes a shipped release: {CMD}\n",
                me = me!()
            ),
            1
        )
    );
    let m = ItemSpec::new("002", "A title", Lane::Mechanical, None);
    assert_eq!(plan(m.clone().with_shipped_fix(fix())), plan(m));
}
