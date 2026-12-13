include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_shipcraft::ShipcraftCli;
use shipmaster_core::{
    DeliveryRead, LockDelivery, PrDelivery, Refusal, ShipcraftReport, ToolError,
};
use std::fs;
use support::*;
const FX: &str = include_str!("fixtures/shipcraft-report.jsonl");
const USAGE2: &str = "shipcraft: error: invalid arguments: report --json; usage: shipcraft --version | shipcraft init [--lang python|node|go] [--github]";
const USAGE2B: &str =
    "     | shipcraft init --lang other --command <cmd> --glob <glob>... [--github]";
fn k2f() -> LockDelivery {
    LockDelivery::new("2f681901527c", "feature", "merged")
        .with_reviews(1, 2, 0)
        .with_first_review_approved(false)
        .with_red_to_merge(2737)
        .with_merge_at(1796600199)
        .with_waiting(213)
}
fn p24() -> PrDelivery {
    PrDelivery::new(24, &["2f681901527c", "607770c8f440", "dd9d9491528a"], 3, 2)
        .with_first_round_approved(false)
        .with_red_to_merge(2737)
}
fn dfx() -> DeliveryRead {
    DeliveryRead::new(
        vec![
            LockDelivery::new("66a3beb6a1da", "feature", "closed"),
            k2f(),
            LockDelivery::new("607770c8f440", "feature", "merged")
                .with_reviews(1, 1, 0)
                .with_first_review_approved(false)
                .with_red_to_merge(1052)
                .with_merge_at(1796600199)
                .with_waiting(213),
            LockDelivery::new("dd9d9491528a", "feature", "merged")
                .with_reviews(1, 0, 0)
                .with_first_review_approved(true)
                .with_red_to_merge(407)
                .with_merge_at(1796600199)
                .with_waiting(213),
            LockDelivery::new("0f3aa6f2593d", "fix", "merged")
                .with_fixes_release("shipcraft-orchestrator-v0.2.0")
                .with_reviews(1, 1, 0)
                .with_first_review_approved(false)
                .with_red_to_merge(5095)
                .with_merge_at(1796675750)
                .with_waiting(4222),
        ],
        vec![
            p24(),
            PrDelivery::new(37, &["0f3aa6f2593d", "ea925b199643"], 2, 1)
                .with_first_round_approved(false)
                .with_red_to_merge(5095),
        ],
        vec![7, 8, 9],
    )
}
fn fake(c: &Case, out: &str, body: &str) -> ShipcraftCli {
    fs::write(c.root.join("out.jsonl"), out).unwrap();
    let p = c.script(
        "shipcraft",
        &format!(
            "printf '%s\\n%s\\n' \"$(pwd -P)\" \"$*\" >> {}\n{body}",
            quote(&c.root.join("log"))
        ),
    );
    ShipcraftCli::with_program(&c.project, &p)
}
fn cat(c: &Case) -> String {
    format!("exec /bin/cat {}", quote(&c.root.join("out.jsonl")))
}
fn run(out: &str) -> Result<Option<DeliveryRead>, ToolError> {
    let c = Case::new("041-report-parse");
    c.write(".shipcraft.toml", "any text");
    fake(&c, out, &cat(&c)).delivery()
}
fn failed(detail: &str) -> Result<Option<DeliveryRead>, ToolError> {
    Err(ToolError::Failed {
        what: "shipcraft report".into(),
        detail: detail.into(),
    })
}
fn lines(parts: &[&str]) -> String {
    format!("{}\n", parts.join("\n"))
}
#[test] // 6: real output, copied locally, including duplicates and ignored kinds.
fn reads_fixture_lock_and_pr_lines_in_order_and_records_skipped_lines() {
    assert_eq!(run(FX), Ok(Some(dfx())));
}
#[test] // 7: headers, versions, null first_at and whole-kind failure.
fn rejects_unreadable_headers_and_kinds_but_accepts_supported_meta() {
    let f: Vec<_> = FX.lines().collect();
    let m = f[0];
    let rest = lines(&f[1..]);
    for input in [String::new(), rest.clone(), format!("\n{FX}")] {
        assert_eq!(run(&input), failed("its first line is not a meta line"));
    }
    for v in ["2", "\"1\""] {
        let meta = format!("{},\"version\":{v}}}", &m[..m.len() - 1]);
        assert_eq!(
            run(&format!("{meta}\n{rest}")),
            failed(&format!(
                "its meta line has version {v}; this {me} reads lines with no version or version 1",
                me = me!()
            ))
        );
    }
    let v1 = format!("{},\"version\":1}}", &m[..m.len() - 1]);
    assert_eq!(run(&format!("{v1}\n{rest}")), Ok(Some(dfx())));
    let mn = m.replace("\"first_at\":1796501371", "\"first_at\":null");
    assert_eq!(
        run(&format!("{mn}\n{rest}")),
        failed(
            "its meta line's first_at is null: shipcraft recorded no run on this machine, so its redos and review counts were not observed"
        )
    );
    let mnv = format!("{},\"version\":2}}", &mn[..mn.len() - 1]);
    assert_eq!(
        run(&format!("{mnv}\n{rest}")),
        failed(concat!(
            "its meta line has version 2; this ",
            me!(),
            " reads lines with no version or version 1"
        ))
    );
    assert_eq!(
        run(&format!(
            "{}\n{rest}",
            m.replace("\"first_at\":1796501371,", "")
        )),
        Ok(Some(dfx()))
    );
    assert_eq!(
        run(&lines(&[m, f[8]])),
        failed(concat!(
            me!(),
            " reads none of its lock lines; the first is line 2"
        ))
    );
    assert_eq!(
        run(&lines(&[m, f[2], r#"{"kind":"merged_pr","pr":1}"#])),
        failed(concat!(
            me!(),
            " reads none of its merged_pr lines; the first is line 3"
        ))
    );
}
#[test] // 7 boundary: invalid rows register no id, later valid rows do; first valid wins.
fn skips_bad_shapes_overflow_and_repeats_without_losing_later_valid_rows() {
    let f: Vec<_> = FX.lines().collect();
    let l = f[2];
    let p = f[9];
    let input=vec![f[0].into(),l.replace("\"redos\":0","\"redos\":-1"),l.replace("\"red_to_merge\":2737","\"red_to_merge\":2737.5"),
        l.replace("\"reviews\":{\"error\":0,\"passed\":1,\"refused\":2}","\"reviews\":{\"passed\":1,\"refused\":2}"),l.replace("\"first_review_approved\":false,",""),
        r#"{"kind":"merged_pr","pr":24,"locks":["2f681901527c",1],"rounds":3,"changes_requested":2,"first_round_approved":false,"red_to_merge":2737}"#.into(),
        p.into(),p.into(),"[]".into(),r#"{"kind":7}"#.into(),p.replace("\"pr\":24","\"pr\":25").replace("\"first_round_approved\":false,",""),"".into(),f[0].into(),l.into(),
        r#"{"kind":"lock","lock":"dd9d9491528a","change_kind":"feature","state":"merged","redos":4294967296,"reviews":{"passed":0,"refused":0,"error":0},"first_review_approved":null,"fixes_release":null,"red_to_merge":null,"unobserved":[]}"#.into()];
    assert_eq!(
        run(&(input.join("\n") + "\n")),
        Ok(Some(DeliveryRead::new(
            vec![k2f()],
            vec![p24()],
            vec![2, 3, 4, 5, 6, 8, 9, 10, 11, 15]
        )))
    );
}
#[test] // 8: no config runs nothing; folder is an error; only report --json runs in project.
fn checks_config_before_spawn_and_ignores_success_stderr() {
    let c = Case::new("041-report-config");
    let cli = fake(&c, FX, &format!("printf 'warn\\n' >&2\n{}", cat(&c)));
    assert_eq!(cli.delivery(), Ok(None));
    assert!(!c.root.join("log").exists());
    fs::create_dir(c.project.join(".shipcraft.toml")).unwrap();
    assert_eq!(
        cli.delivery(),
        Err(ToolError::Failed {
            what: ".shipcraft.toml".into(),
            detail: format!(
                "{} is not a file",
                c.project.join(".shipcraft.toml").display()
            )
        })
    );
    assert!(!c.root.join("log").exists());
    fs::remove_dir(c.project.join(".shipcraft.toml")).unwrap();
    c.write(".shipcraft.toml", "any text");
    assert_eq!(cli.delivery(), Ok(Some(dfx())));
    assert_eq!(
        fs::read_to_string(c.root.join("log")).unwrap(),
        format!(
            "{}\nreport --json\n",
            c.project.canonicalize().unwrap().display()
        )
    );
}
#[test] // 8 process boundaries: missing, exit 2, refused, unstructured failure and signal.
fn classifies_missing_program_refusals_exit_codes_and_signals() {
    let c = Case::new("041-report-exits");
    c.write(".shipcraft.toml", "x");
    let missing = c.root.join("no-such-shipcraft");
    assert_eq!(
        ShipcraftCli::with_program(&c.project, &missing).delivery(),
        Err(ToolError::Missing {
            program: missing.to_str().unwrap().into()
        })
    );
    let usage = format!("{USAGE2}\n{USAGE2B}");
    fs::write(c.root.join("err"), format!("{usage}\n")).unwrap();
    assert_eq!(
        fake(
            &c,
            "",
            &format!("/bin/cat {} >&2\nexit 2", quote(&c.root.join("err")))
        )
        .delivery(),
        failed(&format!("exited with 2; stderr: {usage}"))
    );
    let r = "shipcraft refused: x\nWhy: y\nNext: z";
    assert_eq!(
        fake(
            &c,
            "",
            "printf 'shipcraft refused: x\\nWhy: y\\nNext: z\\n' >&2\nexit 1"
        )
        .delivery(),
        Err(ToolError::Refused(Refusal::verbatim(r).unwrap()))
    );
    assert_eq!(
        fake(&c, "", "printf 'boom\\n' >&2\nexit 1").delivery(),
        failed("exited with 1 without a refusal; stderr: boom")
    );
    assert_eq!(
        fake(&c, "", "kill -KILL $$").delivery(),
        failed("ended by a signal; stderr: ")
    );
}
