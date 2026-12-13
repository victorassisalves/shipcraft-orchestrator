//! Expected decisions from item 013, independent of the runner and adapters.
use shipmaster_core::*;
pub const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
pub const T: &str = "crates/demo/tests/red case.rs";
pub const B: &str = "item/002-rounds-and-sha";
pub const B9: &str = "item/901-readme-word";
pub fn refusal(
    kind: &str,
    id: &str,
    branch: &str,
    lock: &str,
    count: usize,
    first: &str,
) -> Refusal {
    let (what, why, next) = match kind {
        "uncommitted" => (format!("lock {lock} is open but not committed on {branch}"), concat!("shipcraft red wrote it and the RED commit did not happen; ", me!(), " never starts a GREEN on a lock that is not committed").to_owned(), format!("check the tests and the lock with git status; commit them together as the RED (git add --all && git commit -m 'test: RED for item {id}'; Shipcraft's hook checks it) and run {me} run again; or set them aside with git stash push --include-untracked (do not pop that stash on {branch} after the new RED), also when the hook refuses the lock as edited outside shipcraft, and run {me} run again for a new RED", me = me!())),
        "dirty" => (format!("the working tree on {branch} has changes"), format!("{me} resumes an item only from committed facts, and these changes may be an interrupted session's work ({count} changed path(s), the first {first}); {me} never sets work aside or deletes it", me = me!()), format!("look at git status on {branch}; set the changes aside with git stash push --include-untracked (git stash list keeps them), then run {me} run again", me = me!())),
        "no_lock" => (format!("{branch} has commits and no lock"), format!("a RED commit holds the tests and the open lock shipcraft red wrote, and the commits on {branch} hold no lock"), format!("finish the RED by hand on {branch} (shipcraft red, then commit the lock with the tests) and run {me} run again; or start over with git switch main && git branch -D {branch} (this drops every commit on it)", me = me!())),
        "after_red" => (format!("{branch} has commits after the RED commit, and lock {lock} is still open"), format!("commits follow the commit that added lock {lock} while it is open (a GREEN that committed part of its work, a GREEN commit whose lock close was interrupted, or a RED committed in more than one commit); a new GREEN starts only from the RED commit, and {me} never rewrites a branch", me = me!()), format!("if no shipcraft check from an earlier {me} run is still running and the locked tests pass at HEAD, run shipcraft check on {branch} and, when it prints that lock {lock} closes in this commit, commit it with git commit -m 'chore(shipcraft): close lock {}' (Shipcraft's hook runs the locked tests again), then run {me} run again for the PR; otherwise finish the GREEN by hand on {branch} (the commit where the locked tests pass closes the lock) and run {me} run again; or start over with git switch main && git branch -D {branch} (this drops every commit on it)", lock.rsplit('/').next().unwrap().trim_end_matches(".json"), me = me!())),
        "after_close" => (format!("{branch} has commits after lock {lock} closed"), concat!("Shipcraft's hook judges no commit made after a lock closes, and ", me!(), " opens a PR only at the commit that closed the lock").to_owned(), format!("check git log main..{branch}; move the later commits to a new RED and GREEN as AGENTS.md says, or drop them, then run {me} run again", me = me!())),
        "other" => (format!("open locks on {branch}: {lock}"), concat!(me!(), " resumes an item only with no open lock, or with one open lock that its RED committed on its branch").to_owned(), format!("finish the open locks by hand on {branch} as AGENTS.md says, then run {me} run again", me = me!())),
        "mechanical_locks" => (format!("locks on {branch}, the branch of mechanical item {id}: {lock}"), "a mechanical change opens no lock; a change that needs a RED is a behavior change".to_owned(), format!("finish or drop the locks by hand on {branch} as AGENTS.md says, then run {me} run again; or start over with git switch main && git branch -D {branch} (this drops every commit on it), move the item to the behavior lane (drop its Lane: mechanical line, add a ## Frozen interface section, commit it on main) and run {me} run again", me = me!())),
        "unjudged" => (format!("{branch} has commits that {me} did not judge", me = me!()), format!("the mechanical session of item {id} committed, and {me} stopped before it judged the session (the attempt journal has no ok end row for its last green attempt); {me} opens a PR for a mechanical change only after a session that ended cleanly", me = me!()), format!("check the commits with git log main..{branch}; if they hold the whole change, run shipcraft pr on {branch} and merge the PR yourself; otherwise git switch main && git branch -D {branch} to start over")),
        _ => panic!("unknown refusal {kind}"),
    };
    Refusal::new(me!(), &what, &why, &next)
}
pub fn behavior_cases() -> Vec<(BranchFacts, Result<ResumeAt, Refusal>)> {
    let f = || BranchFacts::new(Lane::Behavior);
    let err = |kind, lock, count, first| Err(refusal(kind, "002", B, lock, count, first));
    vec![
        (f(), Ok(ResumeAt::Red)),
        (f().with_head_changed(&[L]), Ok(ResumeAt::Red)),
        (
            f().with_committed(&[L, T])
                .with_open_locks(&[L])
                .with_in_head(&[L])
                .with_head_changed(&[L, T]),
            Ok(ResumeAt::Green { lock: L.into() }),
        ),
        (
            f().with_committed(&[L, T, "crates/demo/src/wip.rs"])
                .with_open_locks(&[L])
                .with_in_head(&[L])
                .with_head_changed(&["crates/demo/src/wip.rs"]),
            err("after_red", L, 0, ""),
        ),
        (
            f().with_committed(&[L, T, "crates/demo/src/green.rs"])
                .with_in_head(&[L])
                .with_head_changed(&[L]),
            Ok(ResumeAt::Pr {
                lock: Some(L.into()),
            }),
        ),
        (
            f().with_committed(&[L, T, "crates/demo/src/green.rs", "README.md"])
                .with_in_head(&[L])
                .with_head_changed(&["README.md"]),
            err("after_close", L, 0, ""),
        ),
        (
            f().with_dirty(&[L, T]).with_open_locks(&[L]),
            err("uncommitted", L, 0, ""),
        ),
        (
            f().with_dirty(&["notes.txt"]),
            err("dirty", "", 1, "notes.txt"),
        ),
        (f().with_committed(&[T]), err("no_lock", "", 0, "")),
        (
            f().with_committed(&[L, ".shipcraft/locks/b.json"])
                .with_open_locks(&[L, ".shipcraft/locks/b.json"])
                .with_in_head(&[L, ".shipcraft/locks/b.json"])
                .with_head_changed(&[L, ".shipcraft/locks/b.json"]),
            err("other", &format!("{L}, .shipcraft/locks/b.json"), 0, ""),
        ),
        (
            f().with_committed(&[L])
                .with_open_locks(&[".shipcraft/locks/other.json"]),
            err("other", ".shipcraft/locks/other.json", 0, ""),
        ),
        (
            f().with_dirty(&[L])
                .with_committed(&[L])
                .with_open_locks(&[L]),
            err("dirty", "", 1, L),
        ),
        (
            f().with_committed(&[".shipcraft/locks/.gitkeep"]),
            err("no_lock", "", 0, ""),
        ),
        (
            f().with_committed(&[".shipcraft/locks/old.json", T])
                .with_head_changed(&[".shipcraft/locks/old.json"]),
            err("no_lock", "", 0, ""),
        ),
        (
            f().with_committed(&[".shipcraft/locks/a.json", L, T])
                .with_in_head(&[".shipcraft/locks/a.json", L])
                .with_head_changed(&[L]),
            Ok(ResumeAt::Pr {
                lock: Some(L.into()),
            }),
        ),
    ]
}
pub fn mechanical_cases() -> Vec<(BranchFacts, Result<ResumeAt, Refusal>)> {
    let f = || BranchFacts::new(Lane::Mechanical);
    let err = |kind, lock, count, first| Err(refusal(kind, "901", B9, lock, count, first));
    vec![
        (f(), Ok(ResumeAt::Session)),
        (
            f().with_committed(&["README.md"]).with_judged(true),
            Ok(ResumeAt::Pr { lock: None }),
        ),
        (
            f().with_committed(&["README.md"]),
            err("unjudged", "", 0, ""),
        ),
        (
            f().with_dirty(&["README.md"]).with_judged(true),
            err("dirty", "", 1, "README.md"),
        ),
        (f().with_judged(true), Ok(ResumeAt::Session)),
        (f().with_dirty(&["a", "b"]), err("dirty", "", 2, "a")),
        (
            f().with_committed(&["README.md", L]).with_judged(true),
            err("mechanical_locks", L, 0, ""),
        ),
        (
            f().with_open_locks(&[".shipcraft/locks/b.json"])
                .with_committed(&[L]),
            err(
                "mechanical_locks",
                &format!(".shipcraft/locks/b.json, {L}"),
                0,
                "",
            ),
        ),
    ]
}
pub fn role(agent: &str) -> Role {
    Role {
        agent: agent.into(),
        model: None,
        effort: None,
    }
}
pub fn s(item: &str, phase: Phase, n: u32) -> JournalRow {
    JournalRow::Start(AttemptStart::new(
        AttemptKey::new(item, phase, n),
        &role("claude"),
        Timestamp::from_unix_millis(1),
        "none",
    ))
}
pub fn e(item: &str, phase: Phase, n: u32, result: AttemptResult) -> JournalRow {
    JournalRow::End(AttemptEnd::new(
        AttemptKey::new(item, phase, n),
        Timestamp::from_unix_millis(2),
        result,
    ))
}
