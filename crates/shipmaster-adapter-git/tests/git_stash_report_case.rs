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

#[test] // criterion 4
fn cased_staged_moved_report_stays_out_of_stash_while_nested_report_is_restored() {
    for name in ["Orq-Wrong-Test.json", "ORQ-WRONG-TEST.JSON"] {
        let c = Case::new("042-stash-case");
        c.baseline();
        let path = std::env::var("PATH").unwrap();
        let git = GitCli::new(&c.project).with_environment(&[
            ("LC_ALL", "C"),
            ("PATH", &path),
            ("HOME", c.home.to_str().unwrap()),
        ]);
        c.write("a.txt", "changed\n");
        c.write("docs/Orq-Wrong-Test.json", "{}");
        c.write(name, r#"{"test":"t::b","reason":"r"}"#);
        c.git(&["add", "-A"]);
        fs::rename(c.project.join(name), c.root.join("kept.json")).unwrap();
        assert!(
            c.git(&["status", "--porcelain"])
                .lines()
                .any(|line| line == format!("AD {name}"))
        );
        git.stash_push(MSG).unwrap();
        assert_eq!(c.git(&["status", "--porcelain"]), "");
        assert_eq!(
            c.git(&[
                "stash",
                "show",
                "--include-untracked",
                "--name-only",
                "stash@{0}"
            ]),
            "a.txt\ndocs/Orq-Wrong-Test.json",
            "{name}"
        );
        let id = Sha::parse(&c.git(&["rev-parse", "stash@{0}"])).unwrap();
        git.stash_restore(&id).unwrap();
        assert!(!c.project.join(name).exists());
        assert_eq!(
            c.git(&["status", "--porcelain"]),
            " M a.txt\nA  docs/Orq-Wrong-Test.json"
        );
        assert_eq!(c.git(&["stash", "list"]), "");
    }
}
