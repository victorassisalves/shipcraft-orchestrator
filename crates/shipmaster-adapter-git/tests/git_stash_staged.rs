include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{Sha, VcsStash};
use std::fs;
use support::Case;
const MSG: &str = concat!(
    me!(),
    ": item 002 green 1 set aside for a wrong-test repair"
);

#[test] // criterion 11: passing control for fac3229
fn staged_moved_report_never_rides_stash_but_nested_report_and_index_do() {
    for report in [true, false] {
        let c = Case::new("038-staged");
        c.baseline();
        let path = std::env::var("PATH").unwrap();
        let git = GitCli::new(&c.project).with_environment(&[
            ("LC_ALL", "C"),
            ("PATH", &path),
            ("HOME", c.home.to_str().unwrap()),
        ]);
        c.write("a.txt", "changed\n");
        if report {
            c.write("new.txt", "new\n");
            c.write("docs/orq-wrong-test.json", "{}");
            c.write("orq-wrong-test.json", r#"{"test":"t::b","reason":"r"}"#);
            c.git(&["add", "-A"]);
            fs::rename(
                c.project.join("orq-wrong-test.json"),
                c.root.join("kept.json"),
            )
            .unwrap();
            assert!(
                c.git(&["status", "--porcelain"])
                    .lines()
                    .any(|l| l == "AD orq-wrong-test.json")
            );
        }
        git.stash_push(MSG).unwrap();
        assert_eq!(c.git(&["status", "--porcelain"]), "");
        let id = Sha::parse(&c.git(&["rev-parse", "stash@{0}"])).unwrap();
        if report {
            assert_eq!(
                c.git(&[
                    "stash",
                    "show",
                    "--include-untracked",
                    "--name-only",
                    "stash@{0}"
                ]),
                "a.txt\ndocs/orq-wrong-test.json\nnew.txt"
            );
            assert_eq!(
                c.git(&["diff", "--name-only", "stash@{0}^1", "stash@{0}^2"]),
                "a.txt\ndocs/orq-wrong-test.json\nnew.txt"
            );
        }
        git.stash_restore(&id).unwrap();
        assert!(!c.project.join("orq-wrong-test.json").exists());
        assert_eq!(
            c.git(&["status", "--porcelain"]),
            if report {
                " M a.txt\nA  docs/orq-wrong-test.json\nA  new.txt"
            } else {
                " M a.txt"
            }
        );
        assert_eq!(c.git(&["stash", "list"]), "");
    }
}
