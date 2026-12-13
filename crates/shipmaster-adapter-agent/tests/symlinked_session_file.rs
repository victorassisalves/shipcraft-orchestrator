//! Item 068: session and child writers refuse links before a write.
#[allow(dead_code)]
#[path = "fixtures/support.rs"]
mod support;
use shipmaster_adapter_agent::ChildProcesses;
use shipmaster_core::{AgentRunner, ChildRequest, Children, Phase, SessionRequest, ToolError};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use support::*;
fn req(c: &Case, d: &Path) -> SessionRequest {
    request(
        &role("codex", None, None),
        Phase::Red,
        &c.project,
        PROMPT,
        20,
    )
    .with_session_dir(d)
}
#[test]
fn session_file_refuses_a_symlinked_orq_folder_or_temporary_file_and_never_spawns() {
    for part in ["orq", "orq/session.json.tmp"] {
        let c = Case::new("068-prepare");
        let g = c.root.join("g");
        fs::create_dir(&g).unwrap();
        let elsewhere = c.root.join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        let outside = c.root.join("outside.txt");
        fs::write(&outside, "keep\n").unwrap();
        if part == "orq" {
            symlink("../elsewhere", g.join("orq")).unwrap();
        } else {
            fs::create_dir(g.join("orq")).unwrap();
            symlink("../../outside.txt", g.join(part)).unwrap();
        }
        assert_eq!(
            c.runner(&Fake::default()).run(&req(&c, &g)).err(),
            Some(ToolError::Failed {
                what: "session file".into(),
                detail: format!(
                    "cannot write {}/orq/session.json: {part} is a symlink",
                    g.display()
                )
            })
        );
        c.never_ran();
        assert_eq!(fs::read_dir(elsewhere).unwrap().count(), 0);
        assert_eq!(fs::read(outside).unwrap(), b"keep\n");
    }
}
#[test]
fn a_session_file_relinked_during_the_session_is_not_emptied_through_the_link() {
    // Run both layouts even on the pre-fix build, then assert their saved observations.
    let mut observations = Vec::new();
    for folder in [false, true] {
        let c = Case::new("068-relink");
        let g = c.root.join("g");
        fs::create_dir(&g).unwrap();
        let parked = c.root.join("parked");
        fs::create_dir(&parked).unwrap();
        let outside = if folder {
            parked.join("session.json")
        } else {
            c.root.join("outside.txt")
        };
        fs::write(&outside, "keep\n").unwrap();
        let sf = g.join("orq/session.json");
        let replace = if folder {
            format!(
                "/bin/mv {} {}\n/bin/ln -s ../parked {}",
                quote(&g.join("orq")),
                quote(&g.join("orq-old")),
                quote(&g.join("orq"))
            )
        } else {
            format!(
                "/bin/rm {}\n/bin/ln -s ../../outside.txt {}",
                quote(&sf),
                quote(&sf)
            )
        };
        let extra = format!(
            "n=0\nwhile [ ! -s {} ]; do n=$((n+1)); [ \"$n\" -le 200 ] || exit 97; /bin/sleep 0.05; done\n{replace}\n",
            quote(&sf)
        );
        let got = end(c
            .runner(&Fake {
                extra: &extra,
                ..Fake::default()
            })
            .run(&req(&c, &g)));
        assert_eq!(got.exit_code(), Some(0), "folder={folder}: {got:?}");
        let link = if folder { g.join("orq") } else { sf };
        assert!(fs::symlink_metadata(link).unwrap().file_type().is_symlink());
        observations.push((folder, fs::read(outside).unwrap()));
    }
    for (folder, bytes) in observations {
        assert_eq!(bytes, b"keep\n", "folder={folder}");
    }
}
#[test]
fn children_refuse_a_symlinked_queue_folder() {
    let c = Case::new("068-child");
    let elsewhere = c.root.join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    let f = c.root.join("q.toml.orq");
    symlink(&elsewhere, &f).unwrap();
    let children = ChildProcesses::new(Path::new("/bin/echo"));
    let got = children.spawn(&ChildRequest::new(
        "p1",
        "901",
        &c.project,
        &c.root.join("q.toml"),
        &[],
        &f.join("logs/p1-901.log"),
    ));
    // Reap a child started by the vulnerable adapter, even when the assertion fails.
    if let Ok(pid) = got {
        while children.try_wait(pid).unwrap().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    assert_eq!(
        got,
        Err(ToolError::Failed {
            what: "child".into(),
            detail: format!("{} is a symlink", f.display())
        })
    );
    assert_eq!(fs::read_dir(elsewhere).unwrap().count(), 0);
}
