include!("../../shipmaster-cli/tests/fixtures/me.rs");

use shipmaster_core::*;
const P: &str = "docs/items/item-002-rounds-and-sha.md";
const MP: &str = "docs/items/item-901-readme-word.md";
const RULES: &str = "# rules\nbe plain\n";
const BP: &str = "version = 1\n";
const RB: &str = "# red brief\nline\n\n";
const GB: &str = "# green brief\n";
const L: &str = ".shipcraft/locks/66a3beb6a1da.json";
const L2: &str = ".shipcraft/locks/0123456789ab.json";
const R: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const H: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const N: &str = "cccccccccccccccccccccccccccccccccccccccc";
const U: &str = "https://github.com/victorassisalves/shipcraft-orchestrator/pull/13";
const BOUNDARY: &str =
    "===== end of the stable part of this pack; this attempt's part follows =====";
const END: &str = "Do this phase only, and start no other session.";
const NO_BRIEF: &str =
    "No brief: the item is on AGENTS.md's mechanical lane, with no RED and no lock.";
fn item() -> ItemSpec {
    ItemSpec::new("002", "A title", Lane::Behavior, Some("fn run();"))
}
fn mi() -> ItemSpec {
    ItemSpec::new("901", "Fix a word", Lane::Mechanical, None)
}
fn ci() -> FixEvidence {
    FixEvidence::ci(
        Sha::parse(H).unwrap(),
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
fn rv() -> FixEvidence {
    FixEvidence::review(
        Sha::parse(N).unwrap(),
        &CommitStatus::new(
            "shipcraft/review",
            StatusState::Failure,
            "on this machine: CHANGES REQUESTED, Blocking 1 (codex)",
        ),
        U,
        &format!(
            "**shipcraft: review executed by codex, on this machine**\n\nCHANGES REQUESTED at {N}\nBlocking: 1\n\n### Blocking 1: x\n\n### Notes\n- y\n"
        ),
    )
}
fn red() -> Pack {
    Pack::new(PackKind::Red, &item(), P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(RB)
}
fn green() -> Pack {
    Pack::new(PackKind::Green, &item(), P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(GB)
        .with_red(L, Sha::parse(R))
}
fn role(phase: &str) -> String {
    format!(
        "You are the {phase} session. Follow the project's rules, its blueprint and the phase brief below, for the item after them."
    )
}
fn block(path: &str, text: &str) -> String {
    format!("----- {path} -----\n{text}\n----- end of {path} -----")
}
fn stable(role: &str, brief: &str) -> String {
    format!(
        "{role}\n\n----- AGENTS.md -----\n# rules\nbe plain\n----- end of AGENTS.md -----\n\n----- architecture/blueprint.toml -----\nversion = 1\n----- end of architecture/blueprint.toml -----\n\n{brief}\n\nItem 002: A title\nItem file: {P}\n\n----- frozen interface (from the item file: the tests call it, and no phase changes it) -----\nfn run();\n----- end of frozen interface -----\n\n{BOUNDARY}\n"
    )
}
#[test] // 1: SHA padding boundaries and many blocks.
fn versions_are_sha256_prefixes_and_kind_names_are_stable() {
    for (bytes, want) in [
        (vec![], "e3b0c44298fc"),
        (b"abc".to_vec(), "ba7816bf8f01"),
        (
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq".to_vec(),
            "248d6a61d206",
        ),
        (vec![b'a'; 55], "9f4390f8d30c"),
        (vec![b'a'; 64], "ffe054fe7ae0"),
        (vec![b'a'; 1_000_000], "cdc76e5c9914"),
    ] {
        let v = PackVersion::of(&bytes);
        assert_eq!(v.as_str(), want);
        assert_eq!(v.to_string(), want);
    }
    for (k, n) in [
        (PackKind::Red, "red"),
        (PackKind::Green, "green"),
        (PackKind::Mechanical, "mechanical"),
        (PackKind::Fix, "fix"),
    ] {
        assert_eq!(k.name(), n);
    }
    assert_eq!(PACK_MAX_BYTES, 120_000);
}
#[test] // 2
fn red_has_exact_order_and_environment_names_only() {
    let p = red().with_env_names(&["DB_PASSWORD=hunter2", "API_KEY", "", "=x", "DB_PASSWORD"]);
    assert_eq!(
        p.text(),
        format!(
            "{}Environment variables (names only): API_KEY, DB_PASSWORD\n{END}",
            stable(
                &role("RED"),
                &block(".shipcraft/briefs/red.md", "# red brief\nline")
            )
        )
    );
    assert!(!p.text().contains("hunter2"));
    assert_eq!(p.kind(), PackKind::Red);
}
#[test] // 3: absence, including a missing interface.
fn missing_parts_are_explicit_and_not_guides() {
    let p = Pack::new(
        PackKind::Red,
        &ItemSpec::new("002", "A title", Lane::Behavior, None),
        P,
    );
    let want = format!(
        "{}\n\nNo AGENTS.md in the checkout.\n\nNo architecture/blueprint.toml in the checkout.\n\nNo .shipcraft/briefs/red.md in the checkout.\n\nItem 002: A title\nItem file: {P}\n\nNo frozen interface in the item file.\n\n{BOUNDARY}\nEnvironment variables (names only): none\n{END}",
        role("RED")
    );
    assert_eq!(p.text(), want);
    assert!(p.guides().is_empty());
    let g = Pack::new(PackKind::Green, &item(), P).text();
    assert_eq!(
        g.lines().nth(6),
        Some("No .shipcraft/briefs/green.md in the checkout.")
    );
    assert!(g.ends_with(&format!(
        "{BOUNDARY}\nEnvironment variables (names only): none\n{END}"
    )));
}
#[test] // 4
fn green_names_red_commit_or_head_and_ignores_other_kind_builders() {
    let g = green();
    let prefix = stable(
        &role("GREEN"),
        &block(".shipcraft/briefs/green.md", "# green brief"),
    );
    assert_eq!(
        g.text(),
        format!(
            "{prefix}Start from the RED commit {R}; its lock {L} is open, and the tests it lists are the contract.\n\nEnvironment variables (names only): none\n{END}"
        )
    );
    assert_eq!(
        g.clone().with_red(L, None).text(),
        format!(
            "{prefix}Start from the RED commit at HEAD; its lock {L} is open, and the tests it lists are the contract.\n\nEnvironment variables (names only): none\n{END}"
        )
    );
    assert_eq!(
        g.clone()
            .with_green_report("r")
            .with_fix(&ci(), 1, 2)
            .text(),
        g.text()
    );
    assert_eq!(
        red().clone().with_red(L, None).with_fix(&ci(), 1, 2).text(),
        red().text()
    );
}
#[test] // 5
fn mechanical_ignores_brief_and_uses_its_three_rules() {
    let p = Pack::new(PackKind::Mechanical, &mi(), MP)
        .with_rules(RULES)
        .with_brief(GB);
    let rules = MechanicalPrompt::new(&mi(), MP).to_string();
    let rules: Vec<_> = rules
        .lines()
        .filter(|l| {
            l.starts_with("Commit the change")
                || l.starts_with("Never run shipcraft red")
                || l.starts_with("Never push")
        })
        .collect();
    assert_eq!(rules.len(), 3);
    let want = format!(
        "You are the MECHANICAL session. Make the change the item file asks for, on AGENTS.md's mechanical lane: no RED, no GREEN and no lock.\n\n{}\n\nNo architecture/blueprint.toml in the checkout.\n\n{NO_BRIEF}\n\nItem 901: Fix a word\nItem file: {MP}\n\nNo frozen interface: the mechanical lane changes no behavior.\n\n{BOUNDARY}\n{}\n\nEnvironment variables (names only): none\nDo this change only, and start no other session.",
        block("AGENTS.md", "# rules\nbe plain"),
        rules.join("\n")
    );
    assert_eq!(p.text(), want);
    assert_eq!(
        p.guides(),
        vec![("AGENTS.md".into(), PackVersion::of(RULES.as_bytes()))]
    );
    assert_eq!(
        p.clone()
            .with_red(L, None)
            .with_fix(&ci(), 1, 2)
            .with_green_report("r")
            .text(),
        p.text()
    );
}
fn fix_rules(prompt: &str) -> String {
    let lines: Vec<_> = prompt
        .lines()
        .skip_while(|l| !l.starts_with("A fix changes product code"))
        .take(6)
        .collect();
    assert_eq!(lines.len(), 6);
    assert!(lines[5].starts_with("Never push, never run shipcraft red"));
    lines.join("\n")
}
#[test] // 6a
fn behavior_fix_has_green_brief_ci_evidence_and_closed_lock_rule() {
    let e = ci();
    let old = FixPrompt::new(&item(), P, &e, 1, 2)
        .with_brief(GB)
        .to_string();
    let p = Pack::new(PackKind::Fix, &item(), P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(GB)
        .with_fix(&e, 1, 2)
        .with_env_names(&["X=1"]);
    let prefix = stable(
        "You are the FIX session, with the GREEN role. Follow the project's rules, its blueprint and the phase brief below, for the item after them.",
        &block(".shipcraft/briefs/green.md", "# green brief"),
    );
    assert_eq!(
        p.text(),
        format!(
            "{prefix}Fix what CI reported at {H} on the checked-out branch: ci round 1 of 2.\nThis is a fix after the lock closed: start from {H} on the checked-out branch, not from the RED commit; the tests the lock listed are protected as the lines below say.\n\nshipcraft/ci is failure at {H}: on this machine: shipcraft ci failed (exit code 1)\nFailing cases in Shipcraft's run record: t::a, t::b\nShipcraft's CI log: /w/.git/shipcraft/output/ci.log (read it there; {me} does not copy it)\n\n{}\n\nEnvironment variables (names only): X\nDo this fix only, and start no other session.",
            fix_rules(&old),
            me = me!()
        )
    );
}
#[test] // 6b
fn mechanical_fix_has_review_evidence_and_no_brief() {
    let e = rv();
    let old = FixPrompt::new(&mi(), MP, &e, 2, 2).to_string();
    let evidence: Vec<_> = old
        .lines()
        .skip_while(|l| !l.starts_with("shipcraft/review is"))
        .take_while(|l| !l.starts_with("A fix changes product code"))
        .collect();
    let evidence = evidence.join("\n");
    let evidence = evidence.trim_end_matches('\n');
    assert!(evidence.ends_with(
        "Fix its Blocking findings only; its notes are not part of this round (AGENTS.md)."
    ));
    let p = Pack::new(PackKind::Fix, &mi(), MP).with_fix(&e, 2, 2);
    assert_eq!(
        p.text(),
        format!(
            "You are the FIX session, with the GREEN role. Follow the project's rules and its blueprint below, for the item after them.\n\nNo AGENTS.md in the checkout.\n\nNo architecture/blueprint.toml in the checkout.\n\n{NO_BRIEF}\n\nItem 901: Fix a word\nItem file: {MP}\n\nNo frozen interface: the mechanical lane changes no behavior.\n\n{BOUNDARY}\nFix what the review reported at {N} on the checked-out branch: review round 2 of 2.\n\n{evidence}\n\n{}\n\nEnvironment variables (names only): none\nDo this fix only, and start no other session.",
            fix_rules(&old)
        )
    );
    assert_eq!(
        p.clone().with_red(L, None).with_green_report("r").text(),
        p.text()
    );
}
#[test] // 7: prefixes are built, including a boundary inside a guide.
fn prefixes_share_stable_bytes_only_and_do_not_search_markers() {
    let a = green().with_env_names(&["A"]);
    let b = green().with_red(L2, Sha::parse(N)).with_env_names(&["B"]);
    assert!(a.prefix().ends_with(&format!("{BOUNDARY}\n")));
    assert_eq!(a.prefix(), b.prefix());
    assert_ne!(a.text(), b.text());
    assert_ne!(a.version(), b.version());
    for p in [&a, &b] {
        assert!(p.text().starts_with(&p.prefix()));
    }
    let f = Pack::new(PackKind::Fix, &item(), P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(GB)
        .with_fix(&ci(), 1, 2);
    let f2 = f.clone().with_fix(&rv(), 2, 2);
    assert_eq!(f.prefix(), f2.prefix());
    assert_ne!(f.text(), f2.text());
    assert_ne!(red().prefix().lines().next(), a.prefix().lines().next());
    let j = ItemSpec::new("003", "A title", Lane::Behavior, Some("fn run();"));
    let j = Pack::new(PackKind::Green, &j, P)
        .with_rules(RULES)
        .with_blueprint(BP)
        .with_brief(GB)
        .with_red(L, Sha::parse(R))
        .with_env_names(&["A"]);
    let at = a
        .text()
        .bytes()
        .zip(j.text().bytes())
        .position(|(x, y)| x != y)
        .unwrap();
    assert!(a.text()[..at].ends_with("Item 00"));
    assert_eq!(&a.text()[at..at + 1], "2");
    assert_eq!(&j.text()[at..at + 1], "3");
    let p = Pack::new(PackKind::Green, &item(), P).with_rules(&format!("x\n{BOUNDARY}\ny\n"));
    assert_eq!(p.prefix().matches(BOUNDARY).count(), 2);
    assert!(p.prefix().ends_with(&format!("{BOUNDARY}\n")));
    assert_eq!(
        &p.text()[p.prefix().len()..],
        format!("Environment variables (names only): none\n{END}")
    );
}
#[test] // 8: raw bytes, before trimming.
fn guides_hash_original_text_and_pack_hashes_full_prompt() {
    let g = green();
    assert_eq!(
        g.guides(),
        vec![
            (
                ".shipcraft/briefs/green.md".into(),
                PackVersion::of(GB.as_bytes())
            ),
            ("AGENTS.md".into(), PackVersion::of(RULES.as_bytes())),
            (
                "architecture/blueprint.toml".into(),
                PackVersion::of(BP.as_bytes())
            )
        ]
    );
    assert_eq!(g.version(), PackVersion::of(g.text().as_bytes()));
    assert_eq!(
        red().guides()[0],
        (
            ".shipcraft/briefs/red.md".into(),
            PackVersion::of(RB.as_bytes())
        )
    );
    assert_ne!(
        PackVersion::of(RB.as_bytes()),
        PackVersion::of(RB.trim_end().as_bytes())
    );
    let blank = Pack::new(PackKind::Red, &item(), P)
        .with_rules("\r\n")
        .with_brief("");
    assert!(blank.text().contains(&block("AGENTS.md", "")));
    assert!(
        blank
            .text()
            .contains(&block(".shipcraft/briefs/red.md", ""))
    );
    assert_eq!(blank.guides().len(), 2);
}
#[test] // 9: sanitized report and byte cap.
fn red_repair_report_is_after_prefix_and_filtered_then_capped() {
    let p = red();
    let report = p
        .clone()
        .with_green_report("The test t::a expects 3; the item says 4.\n\u{1b}[0m\n\n");
    let start = "----- the GREEN's report: a locked test looks wrong; repair it from the item file and this report, never from GREEN code -----";
    let end = "----- end of the GREEN's report -----";
    assert_eq!(report.prefix(), p.prefix());
    assert_eq!(
        &report.text()[report.prefix().len()..],
        format!(
            "{start}\nThe test t::a expects 3; the item says 4.\n[0m\n{end}\n\nEnvironment variables (names only): none\n{END}"
        )
    );
    let long = p.clone().with_green_report(&"x".repeat(40_000));
    assert_eq!(
        &long.text()[long.prefix().len()..],
        format!(
            "{start}\n{}\n(cut at 32768 bytes)\n{end}\n\nEnvironment variables (names only): none\n{END}",
            "x".repeat(32768)
        )
    );
    let unicode = p.with_green_report(&format!("{}éz", "x".repeat(32767)));
    assert!(unicode.text().contains(&format!(
        "{}\n(cut at 32768 bytes)\n{end}",
        "x".repeat(32767)
    )));
}
#[test] // 10
fn start_guides_are_optional_sorted_and_keep_first_duplicate() {
    let role = Role {
        agent: "claude".into(),
        model: None,
        effort: None,
    };
    let s = AttemptStart::new(
        AttemptKey::new("002", Phase::Green, 1),
        &role,
        Timestamp::from_unix_millis(1),
        "none",
    )
    .with_lock(L)
    .with_red_commit(Sha::parse(R).unwrap());
    assert_eq!(s.guides(), None);
    let got = s.clone().with_guides(&[("b", "2"), ("a", "1"), ("b", "3")]);
    assert_eq!(
        got.guides(),
        Some(vec![("a".into(), "1".into()), ("b".into(), "2".into())].as_slice())
    );
    assert_eq!(s.clone().with_guides(&[]).guides(), Some([].as_slice()));
    assert_eq!(
        (
            got.key(),
            got.role(),
            got.at(),
            got.pack(),
            got.red_commit(),
            got.lock(),
            got.fix()
        ),
        (
            s.key(),
            s.role(),
            s.at(),
            s.pack(),
            s.red_commit(),
            s.lock(),
            s.fix()
        )
    );
}
