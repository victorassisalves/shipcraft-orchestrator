include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::{
    ItemError, ItemSource, ItemSpec, Lane, Plan, ProjectStatus, Refusal, Role, Roles,
    ShipcraftRead, ToolError, dry_run,
};
use std::cell::RefCell;
use std::rc::Rc;

type Calls = Rc<RefCell<Vec<&'static str>>>;
struct Ship {
    roles: Result<Option<Roles>, ToolError>,
    status: Result<ProjectStatus, ToolError>,
    calls: Calls,
}
impl ShipcraftRead for Ship {
    fn roles(&self) -> Result<Option<Roles>, ToolError> {
        self.calls.borrow_mut().push("roles");
        self.roles.clone()
    }
    fn status(&self) -> Result<ProjectStatus, ToolError> {
        self.calls.borrow_mut().push("status");
        self.status.clone()
    }
}
struct Source {
    result: Result<ItemSpec, ItemError>,
    calls: Calls,
}
impl ItemSource for Source {
    fn load(&self, item: &str) -> Result<ItemSpec, ItemError> {
        assert_eq!(item, "002");
        self.calls.borrow_mut().push("load");
        self.result.clone()
    }
}
fn codex() -> Role {
    Role {
        agent: "codex".into(),
        model: Some("gpt-6.1-sol".into()),
        effort: Some("medium".into()),
    }
}
fn claude() -> Role {
    Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    }
}
fn setup(lane: Lane) -> (Ship, Source) {
    let calls = Rc::new(RefCell::new(Vec::new()));
    (
        Ship {
            roles: Ok(Some(Roles {
                red: Some(codex()),
                green: Some(claude()),
                review: Some(codex()),
            })),
            status: Ok(ProjectStatus::new("main", &[])),
            calls: calls.clone(),
        },
        Source {
            result: Ok(ItemSpec::new("002", "A title", lane, Some("fn run();"))),
            calls,
        },
    )
}
fn run(ship: &Ship, source: &Source) -> Result<Plan, Refusal> {
    dry_run("project", "002", ship, source)
}
fn ordered(text: &str, expected: &[&str]) {
    let mut lines = text.lines();
    for line in expected {
        assert!(
            lines.any(|got| got == *line),
            "missing or out of order: {line:?} in {text:?}"
        );
    }
}
fn refused(result: Result<Plan, Refusal>, first: &str, why: Option<&str>) {
    assert!(result.is_err(), "expected refusal");
    let refusal = result.unwrap_err();
    assert_eq!(refusal.text().lines().next(), Some(first));
    assert_eq!(refusal.by(), me!());
    assert_eq!(
        refusal.what(),
        first.strip_prefix(concat!(me!(), " refused: ")).unwrap()
    );
    assert_eq!(refusal.to_string(), refusal.text());
    if let Some(detail) = why {
        assert!(refusal.text().contains(&format!("\nWhy: {detail}\n")));
    }
}

#[test] // AC 1: all accessors and ordered lines; no adjacency assumption.
fn behavior_plan_uses_live_roles_and_ordered_lines() {
    let (ship, source) = setup(Lane::Behavior);
    let result = run(&ship, &source);
    assert!(result.is_ok(), "{result:?}");
    let plan = result.unwrap();
    assert_eq!(plan.item(), source.result.as_ref().unwrap());
    assert_eq!(plan.status(), ship.status.as_ref().unwrap());
    assert_eq!(plan.red(), Some(&codex()));
    assert_eq!(plan.green(), &claude());
    assert_eq!(plan.review(), Some(&codex()));
    let text = plan.to_string();
    ordered(
        &text,
        &[
            concat!(me!(), ": item 002: A title"),
            concat!(me!(), ": project project, branch main, open locks: none"),
            concat!(me!(), ": lane behavior"),
            concat!(me!(), ": red: codex (gpt-6.1-sol, effort medium)"),
            concat!(me!(), ": green: claude"),
            concat!(me!(), ": review: codex (gpt-6.1-sol, effort medium)"),
            concat!(me!(), ": dry run: no session started"),
        ],
    );
    assert!(!text.ends_with('\n'));
    assert_eq!(*ship.calls.borrow(), ["roles", "status", "load"]);
}
#[test] // AC 2
fn mechanical_plan_needs_neither_red_nor_interface() {
    let (mut ship, mut source) = setup(Lane::Mechanical);
    ship.roles.as_mut().unwrap().as_mut().unwrap().red = None;
    source.result = Ok(ItemSpec::new("002", "A title", Lane::Mechanical, None));
    let result = run(&ship, &source);
    assert!(result.is_ok(), "{result:?}");
    let plan = result.unwrap();
    assert_eq!(plan.red(), None);
    assert_eq!(plan.green(), &claude());
    ordered(
        &plan.to_string(),
        &[
            concat!(me!(), ": lane mechanical"),
            concat!(me!(), ": red: skipped (mechanical lane)"),
            concat!(me!(), ": green: claude"),
        ],
    );
}
#[test] // AC 2 boundary: configured red is still skipped, review default is explicit.
fn mechanical_plan_skips_configured_red_and_shows_locks_and_review_default() {
    let (mut ship, source) = setup(Lane::Mechanical);
    ship.roles.as_mut().unwrap().as_mut().unwrap().review = None;
    ship.status = Ok(ProjectStatus::new("topic", &["a.json", "b.json"]));
    let result = run(&ship, &source);
    assert!(result.is_ok(), "{result:?}");
    let plan = result.unwrap();
    assert_eq!(plan.red(), None);
    assert_eq!(plan.review(), None);
    assert_eq!(plan.status().open_locks(), ["a.json", "b.json"]);
    ordered(
        &plan.to_string(),
        &[
            concat!(
                me!(),
                ": project project, branch topic, open locks: a.json, b.json"
            ),
            concat!(me!(), ": lane mechanical"),
            concat!(me!(), ": red: skipped (mechanical lane)"),
            concat!(me!(), ": green: claude"),
            concat!(
                me!(),
                ": review: not set in .shipcraft.toml (Shipcraft's default applies)"
            ),
            concat!(me!(), ": dry run: no session started"),
        ],
    );
}
#[test] // AC 3: first refusal wins even when the later reads would fail.
fn non_shipcraft_project_stops_before_status_and_item() {
    let (mut ship, mut source) = setup(Lane::Behavior);
    ship.roles = Ok(None);
    ship.status = Err(ToolError::Missing {
        program: "shipcraft".into(),
    });
    source.result = Err(ItemError::NotFound { item: "002".into() });
    refused(
        run(&ship, &source),
        concat!(
            me!(),
            " refused: project does not use Shipcraft (no .shipcraft.toml)"
        ),
        None,
    );
    assert_eq!(*ship.calls.borrow(), ["roles"]);
}
#[test] // AC 4
fn shipcraft_refusal_is_returned_unchanged_before_loading_item() {
    let (mut ship, source) = setup(Lane::Behavior);
    let sample = include_str!("fixtures/refusal.txt").trim_end_matches('\n');
    let refusal = Refusal::verbatim(sample);
    assert!(refusal.is_some(), "live refusal must parse");
    let refusal = refusal.unwrap();
    ship.status = Err(ToolError::Refused(refusal.clone()));
    assert_eq!(run(&ship, &source), Err(refusal.clone()));
    assert_eq!(refusal.by(), "shipcraft");
    assert_eq!(refusal.text(), sample);
    assert_eq!(*ship.calls.borrow(), ["roles", "status"]);
}
#[test] // AC 5: both port methods, explicit path as well as PATH name.
fn missing_program_from_either_read_becomes_orq_refusal() {
    for from_roles in [false, true] {
        for program in ["shipcraft", "/missing/tool"] {
            let (mut ship, source) = setup(Lane::Behavior);
            let error = ToolError::Missing {
                program: program.into(),
            };
            if from_roles {
                ship.roles = Err(error);
            } else {
                ship.status = Err(error);
            }
            refused(
                run(&ship, &source),
                &format!(
                    "{me} refused: {program} is not installed or not on PATH",
                    me = me!()
                ),
                None,
            );
            assert_eq!(
                *ship.calls.borrow(),
                if from_roles {
                    vec!["roles"]
                } else {
                    vec!["roles", "status"]
                }
            );
        }
    }
}
#[test] // AC 5
fn failed_read_preserves_what_and_detail_and_stops() {
    for from_roles in [false, true] {
        let (mut ship, source) = setup(Lane::Behavior);
        let what = if from_roles {
            ".shipcraft.toml"
        } else {
            "shipcraft status"
        };
        let error = ToolError::Failed {
            what: what.into(),
            detail: "sample detail".into(),
        };
        if from_roles {
            ship.roles = Err(error);
        } else {
            ship.status = Err(error);
        }
        refused(
            run(&ship, &source),
            &format!("{me} refused: {what} failed", me = me!()),
            Some("sample detail"),
        );
        assert_eq!(
            *ship.calls.borrow(),
            if from_roles {
                vec!["roles"]
            } else {
                vec!["roles", "status"]
            }
        );
    }
}
#[test] // AC 6: role checks follow item loading; red precedes green and interface.
fn lane_required_roles_are_checked_in_order() {
    for (lane, red, green, phase) in [
        (Lane::Behavior, false, false, "red"),
        (Lane::Behavior, true, false, "green"),
        (Lane::Mechanical, false, false, "green"),
    ] {
        let (mut ship, mut source) = setup(lane);
        ship.roles = Ok(Some(Roles {
            red: red.then(codex),
            green: green.then(claude),
            review: None,
        }));
        source.result = Ok(ItemSpec::new("002", "A title", lane, None));
        refused(
            run(&ship, &source),
            &format!(
                "{me} refused: no {phase} role in .shipcraft.toml [roles]",
                me = me!()
            ),
            None,
        );
        assert_eq!(*ship.calls.borrow(), ["roles", "status", "load"]);
    }
}
#[test] // AC 7
fn behavior_requires_a_nonblank_frozen_interface() {
    for interface in [None, Some(""), Some(" \n\t ")] {
        let (ship, mut source) = setup(Lane::Behavior);
        source.result = Ok(ItemSpec::new("002", "A title", Lane::Behavior, interface));
        refused(
            run(&ship, &source),
            concat!(me!(), " refused: item 002 has no frozen interface"),
            None,
        );
    }
}
#[test] // AC 8: paths must keep port order; no accidental core sorting.
fn item_errors_become_refusals_before_role_checks() {
    for (error, first, why) in [
        (
            ItemError::NotFound { item: "002".into() },
            concat!(me!(), " refused: item 002 not found"),
            None,
        ),
        (
            ItemError::Ambiguous {
                item: "002".into(),
                paths: vec!["z.md".into(), "a.md".into()],
            },
            concat!(
                me!(),
                " refused: item 002 matches more than one file: z.md, a.md"
            ),
            None,
        ),
        (
            ItemError::Unreadable {
                path: "docs/items/a.md".into(),
                detail: "bad title".into(),
            },
            concat!(me!(), " refused: item file docs/items/a.md cannot be read"),
            Some("bad title"),
        ),
    ] {
        let (mut ship, mut source) = setup(Lane::Behavior);
        ship.roles = Ok(Some(Roles::default()));
        source.result = Err(error);
        refused(run(&ship, &source), first, why);
        assert_eq!(*ship.calls.borrow(), ["roles", "status", "load"]);
    }
}
#[test] // AC 9
fn refusal_construction_and_verbatim_keep_exact_text() {
    let refusal = Refusal::new(me!(), "sample", "detail", "action");
    assert_eq!(
        refusal.text(),
        concat!(me!(), " refused: sample\nWhy: detail\nNext: action")
    );
    assert_eq!(refusal.to_string(), refusal.text());
    assert_eq!(refusal.by(), me!());
    assert_eq!(refusal.what(), "sample");
    let text = "shipcraft refused: sample\nWhy: first\n  second\nNext: third\n  fourth";
    let parsed = Refusal::verbatim(&format!("{text}\n\n"));
    assert!(parsed.is_some());
    let parsed = parsed.unwrap();
    assert_eq!(parsed.text(), text);
    assert_eq!(parsed.to_string(), text);
    assert_eq!(parsed.by(), "shipcraft");
    assert_eq!(parsed.what(), "sample");
    for invalid in [
        "",
        concat!(me!(), ": sample\nWhy: detail\nNext: action"),
        concat!(me!(), " refused: sample\nNext: action"),
        concat!(me!(), " refused: sample\nWhy: detail"),
        concat!(me!(), " refused: sample\nNext: action\nWhy: detail"),
        concat!(
            "notice\n",
            me!(),
            " refused: sample\nWhy: detail\nNext: action"
        ),
    ] {
        assert_eq!(Refusal::verbatim(invalid), None, "{invalid:?}");
    }
}
#[test] // AC 9
fn role_display_has_all_four_forms_without_defaults() {
    for (role, text) in [
        (codex(), "codex (gpt-6.1-sol, effort medium)"),
        (
            Role {
                effort: None,
                ..codex()
            },
            "codex (gpt-6.1-sol)",
        ),
        (
            Role {
                model: None,
                ..codex()
            },
            "codex (effort medium)",
        ),
        (claude(), "claude"),
    ] {
        assert_eq!(role.to_string(), text);
    }
}
