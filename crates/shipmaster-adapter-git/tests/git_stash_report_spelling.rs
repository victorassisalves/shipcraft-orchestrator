include!("../../shipmaster-cli/tests/fixtures/me.rs");

#[allow(dead_code)]
#[path = "fixtures/run_support.rs"]
mod support;
use shipmaster_adapter_git::GitCli;
use shipmaster_core::{Sha, ToolError, VcsStash};
use std::cell::RefCell;
use std::fs;
use support::Case;
const MSG: &str = concat!(
    me!(),
    ": item 002 green 1 set aside for a wrong-test repair"
);
const FB05: &str = "orq-wrong-te\u{fb05}.json";
const BODY: &str = r#"{"test":"t::b","reason":"r"}"#;
fn listing(c: &Case, args: &[&str]) -> String {
    let mut full = vec!["-c", "core.quotepath=false"];
    full.extend_from_slice(args);
    c.git(&full)
}
#[test] // criterion 13
fn explicit_spelling_stays_out_of_stash_and_paths_are_literal() {
    // Each sub-case gets a fresh repository; the report is moved under its actual spelling.
    for literal_boundary in [false, true] {
        let c = Case::new(if literal_boundary {
            "043-stash-literal"
        } else {
            "043-stash-spelling"
        });
        c.baseline();
        let path = std::env::var("PATH").unwrap();
        let git = GitCli::new(&c.project).with_environment(&[
            ("LC_ALL", "C"),
            ("PATH", &path),
            ("HOME", c.home.to_str().unwrap()),
        ]);
        if !literal_boundary {
            c.write("a.txt", "changed\n");
            c.write("orq-*.json", "{}");
        }
        c.write("orq-a.json", "{}");
        c.write(FB05, BODY);
        c.git(&["add", "-A"]);
        fs::rename(c.project.join(FB05), c.root.join("kept.json")).unwrap();
        assert!(
            listing(&c, &["status", "--porcelain"])
                .lines()
                .any(|l| l == format!("AD {FB05}"))
        );
        let unstage = if literal_boundary { "orq-*.json" } else { FB05 };
        git.stash_push_unstaging(MSG, &[unstage.to_owned()])
            .unwrap();
        assert_eq!(listing(&c, &["status", "--porcelain"]), "");
        let stashed = listing(
            &c,
            &[
                "stash",
                "show",
                "--include-untracked",
                "--name-only",
                "stash@{0}",
            ],
        );
        if literal_boundary {
            assert_eq!(stashed, format!("orq-a.json\n{FB05}"));
        } else {
            assert_eq!(stashed, "a.txt\norq-*.json\norq-a.json");
            let id = Sha::parse(&c.git(&["rev-parse", "stash@{0}"])).unwrap();
            git.stash_restore(&id).unwrap();
            assert!(!c.project.join(FB05).exists());
            assert_eq!(
                listing(&c, &["status", "--porcelain"]),
                " M a.txt\nA  orq-*.json\nA  orq-a.json"
            );
            assert_eq!(c.git(&["stash", "list"]), "");
        }
    }
}
#[test] // criterion 14: control
fn unstaging_default_delegates_to_existing_stash_push() {
    struct Basic(RefCell<Vec<String>>);
    impl VcsStash for Basic {
        fn stash_entries(&self) -> Result<Vec<(Sha, String)>, ToolError> {
            Ok(vec![])
        }
        fn stash_push(&self, message: &str) -> Result<(), ToolError> {
            self.0.borrow_mut().push(format!("push:{message}"));
            Ok(())
        }
        fn stash_restore(&self, _stash: &Sha) -> Result<(), ToolError> {
            Ok(())
        }
    }
    let basic = Basic(RefCell::new(vec![]));
    assert_eq!(basic.stash_push_unstaging(MSG, &[FB05.to_owned()]), Ok(()));
    assert_eq!(*basic.0.borrow(), vec![format!("push:{MSG}")]);
}
