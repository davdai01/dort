mod support;

use dort_core::{
    Error,
    adoption::Boundary,
    journal::{self, Phase},
    lifecycle,
    local::RepositoryRegistry,
    pins::CommitOid,
    planner::{self, Request},
    recovery,
    state::WriterLock,
    sync::{self, FetchPreview, Incoming, Preview},
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

struct Fixture {
    home: support::TestHome,
    repo: PathBuf,
    remote: PathBuf,
    git: PathBuf,
    repo_id: String,
}

impl Fixture {
    fn new() -> Option<Self> {
        let git = [
            "/usr/bin/git",
            "/opt/homebrew/bin/git",
            "/usr/local/bin/git",
        ]
        .into_iter()
        .map(PathBuf::from)
        .find(|p| p.is_file())?;
        let home = support::TestHome::new();
        let repo = home.sandbox.path().canonicalize().unwrap().join("repo");
        fs::create_dir(&repo).unwrap();
        let remote = home.repository("upstream");
        let mut fixture = Self {
            home,
            repo,
            remote,
            git,
            repo_id: String::new(),
        };
        fixture.run(&fixture.remote, &["init", "--initial-branch=main"]);
        fs::write(
            fixture.remote.join("dort.toml"),
            r#"schema = 1
[[files]]
id = "live"
source = "settings"
target = "~/.live"
mode = "link"
[[files]]
id = "pin"
source = "settings"
target = "~/.pin"
mode = "link"
"#,
        )
        .unwrap();
        fs::write(fixture.remote.join("settings"), "first\n").unwrap();
        fixture.commit();
        fixture.run(
            &fixture.repo,
            &["clone", "--no-local", fixture.remote.to_str().unwrap(), "."],
        );
        let host = &fixture.home.host;
        let lock = WriterLock::acquire(host).unwrap();
        fixture.repo_id = RepositoryRegistry::register(host, &lock, &fixture.repo).unwrap();
        let plan =
            planner::plan(planner::observe(host, &fixture.repo, &[], Request::Apply).unwrap());
        lifecycle::execute(
            host,
            &lock,
            lifecycle::Approval::from_plan(plan).unwrap(),
            |_| Ok(()),
        )
        .unwrap();
        Some(fixture)
    }
    fn run(&self, root: &Path, args: &[&str]) -> Vec<u8> {
        let output = Command::new(&self.git)
            .current_dir(root)
            .env_clear()
            .env("HOME", &self.home.host.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "Git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    }
    fn head(&self, root: &Path) -> String {
        String::from_utf8(self.run(root, &["rev-parse", "HEAD"]))
            .unwrap()
            .trim()
            .into()
    }
    fn commit(&self) {
        self.run(&self.remote, &["add", "--all"]);
        self.run(&self.remote, &["commit", "-m", "fixture"]);
    }
    fn target(&self, name: &str) -> PathBuf {
        self.home.host.home.join(format!(".{name}"))
    }
    fn pin(&self) -> Preview {
        Preview::pin(&self.home.host, &self.repo, &self.git, "pin").unwrap()
    }
    fn fetch(&self) -> FetchPreview {
        FetchPreview::prepare(&self.home.host, &self.repo, &self.git, None, None).unwrap()
    }
    fn change(&self, content: &str) {
        fs::write(self.remote.join("settings"), content).unwrap();
        self.commit();
    }
}

#[test]
fn exact_commit_changes_only_the_pin_and_fetch_never_touches_checkout_or_home() {
    let Some(f) = Fixture::new() else { return };
    let old_live = fs::read_link(f.target("pin")).unwrap();
    let preview = f.pin();
    assert!(!preview.review().pinned_links[0].contents_or_mode_change);
    drop(preview);
    assert_eq!(fs::read_link(f.target("pin")).unwrap(), old_live);
    f.pin().approve().execute().unwrap();
    let retained = fs::read_link(f.target("pin")).unwrap();
    assert_ne!(retained, old_live);
    assert_eq!(fs::read(&retained).unwrap(), b"first\n");
    let head = f.head(&f.repo);
    let refs = f.run(&f.repo, &["show-ref"]);
    let index = fs::read(f.repo.join(".git/index")).unwrap();
    f.change("second\n");
    let fetched = f.fetch().approve().execute().unwrap();
    let Incoming::Available { review } = fetched else {
        panic!("{}", fetched.human())
    };
    let candidate = review.review().candidate.clone();
    assert_eq!(review.review().live_links, vec![f.target("live")]);
    assert_eq!(fs::read_link(f.target("pin")).unwrap(), retained);
    assert_eq!(fs::read(f.target("live")).unwrap(), b"first\n");
    assert_eq!(f.head(&f.repo), head);
    assert_eq!(f.run(&f.repo, &["show-ref"]), refs);
    assert_eq!(fs::read(f.repo.join(".git/index")).unwrap(), index);
    fs::write(f.repo.join("settings"), "checkout edit\n").unwrap();
    assert_eq!(fs::read(f.target("live")).unwrap(), b"checkout edit\n");
    assert_eq!(fs::read(f.target("pin")).unwrap(), b"first\n");
    f.change("third\n");
    f.fetch().approve().execute().unwrap();
    review.approve().execute().unwrap();
    assert_eq!(fs::read(f.target("live")).unwrap(), b"checkout edit\n");
    assert_eq!(fs::read(f.target("pin")).unwrap(), b"second\n");
    assert_eq!(fs::read(&retained).unwrap(), b"first\n");
    assert_eq!(
        sync::status(&f.home.host, &f.repo).unwrap()[0].active,
        candidate
    );
    assert_eq!(f.run(&f.repo, &["show-ref"]), refs);
    assert_eq!(fs::read(f.repo.join(".git/index")).unwrap(), index);
    let plan = planner::plan(planner::observe(&f.home.host, &f.repo, &[], Request::Apply).unwrap());
    assert!(!plan.has_blockers());
    assert!(matches!(plan.files[1].outcome, planner::Outcome::NoOp));
}

#[test]
fn conflicts_block_and_repair_only_recreates_a_missing_link() {
    let Some(f) = Fixture::new() else { return };
    let stale = f.pin().approve();
    fs::remove_file(f.target("pin")).unwrap();
    fs::write(f.target("pin"), "unrelated\n").unwrap();
    assert!(stale.execute().is_err());
    assert_eq!(fs::read(f.target("pin")).unwrap(), b"unrelated\n");
    fs::remove_file(f.target("pin")).unwrap();
    std::os::unix::fs::symlink(f.repo.join("settings"), f.target("pin")).unwrap();
    f.pin().approve().execute().unwrap();
    f.change("second\n");
    let Incoming::Available { review } = f.fetch().approve().execute().unwrap() else {
        panic!()
    };
    fs::remove_file(f.target("pin")).unwrap();
    let plan = planner::plan(planner::observe(&f.home.host, &f.repo, &[], Request::Apply).unwrap());
    assert!(plan.has_blockers());
    assert!(review.approve().execute().is_err());
    let repair = Preview::repair(&f.home.host, &f.repo, "pin").unwrap();
    fs::write(f.target("pin"), "another unrelated file\n").unwrap();
    assert!(repair.approve().execute().is_err());
    assert_eq!(
        fs::read(f.target("pin")).unwrap(),
        b"another unrelated file\n"
    );
    fs::remove_file(f.target("pin")).unwrap();
    Preview::repair(&f.home.host, &f.repo, "pin")
        .unwrap()
        .approve()
        .execute()
        .unwrap();
    assert_eq!(fs::read(f.target("pin")).unwrap(), b"first\n");
}

#[test]
fn pin_requires_the_reviewed_live_link() {
    let Some(f) = Fixture::new() else { return };
    let target = f.target("pin");
    let source = f.repo.join("settings");
    let alternate = Path::new("../repo/settings");
    fs::remove_file(&target).unwrap();
    std::os::unix::fs::symlink(alternate, &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"first\n");
    assert!(Preview::pin(&f.home.host, &f.repo, &f.git, "pin").is_err());
    assert_eq!(fs::read_link(&target).unwrap(), alternate);
    fs::remove_file(&target).unwrap();
    std::os::unix::fs::symlink(source, &target).unwrap();
    f.pin().approve().execute().unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"first\n");
}

#[test]
fn refuses_unreadable_history_missing_source_and_content_filters() {
    let Some(f) = Fixture::new() else { return };
    f.pin().approve().execute().unwrap();
    assert!(matches!(
        f.fetch().approve().execute().unwrap(),
        Incoming::AlreadyCurrent { .. }
    ));
    fs::remove_file(f.remote.join("settings")).unwrap();
    f.commit();
    let report = f.fetch().approve().execute().unwrap();
    assert!(matches!(report, Incoming::NeedsAttention { .. }));
    assert!(report.human().contains("missing"));
    fs::write(f.remote.join(".gitattributes"), "settings filter=blocked\n").unwrap();
    f.change("third\n");
    let report = f.fetch().approve().execute().unwrap();
    assert!(report.human().contains("external content filter"));
    f.run(&f.remote, &["checkout", "--orphan", "other"]);
    fs::remove_file(f.remote.join(".gitattributes")).unwrap();
    f.change("unrelated commit\n");
    let report = FetchPreview::prepare(&f.home.host, &f.repo, &f.git, None, Some("other"))
        .unwrap()
        .approve()
        .execute()
        .unwrap();
    assert!(
        report
            .human()
            .contains("does not contain the active commit")
    );
    assert_eq!(fs::read(f.target("pin")).unwrap(), b"first\n");
    f.run(
        &f.repo,
        &["config", "url.ext::unsafe.insteadOf", "https://"],
    );
    assert!(FetchPreview::prepare(&f.home.host, &f.repo, &f.git, None, None).is_err());
}

#[test]
fn interruption_after_home_or_record_exchange_rolls_back_and_reserves_the_target() {
    for boundary in [1, 2] {
        let Some(f) = Fixture::new() else { return };
        let initial = f.pin().approve().execute().unwrap();
        let old = fs::read_link(f.target("pin")).unwrap();
        f.change("second\n");
        let Incoming::Available { review } = f.fetch().approve().execute().unwrap() else {
            panic!()
        };
        let candidate = review.review().candidate.clone();
        let result = review.approve().execute_with_observer(|event| {
            if event.boundary == Boundary::Mutation && event.sequence == boundary {
                return Err(Error::Invalid("interrupted".into()));
            }
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(fs::read(f.target("pin")).unwrap(), b"second\n");
        assert_eq!(fs::read(&old).unwrap(), b"first\n");
        let pending = journal::diagnose(&f.home.host)
            .unwrap()
            .into_iter()
            .find(|d| d.blocks_writes())
            .unwrap();
        assert_eq!(pending.journal_schema, Some(7));
        assert!(sync::status(&f.home.host, &f.repo).is_err());
        assert!(recovery::preview(&f.home.host, &f.repo_id, &initial.transaction_id).is_err());
        let preview = recovery::preview(&f.home.host, &f.repo_id, &pending.transaction_id).unwrap();
        let lock = WriterLock::acquire(&f.home.host).unwrap();
        recovery::execute(
            &f.home.host,
            &lock,
            recovery::Approval::from_preview(preview).unwrap(),
        )
        .unwrap();
        assert_eq!(fs::read_link(f.target("pin")).unwrap(), old);
        assert!(
            journal::diagnose(&f.home.host)
                .unwrap()
                .into_iter()
                .any(|d| d.phase == Some(Phase::RolledBack))
        );
        let report = sync::incoming(
            &f.home.host,
            &f.repo,
            &f.git,
            CommitOid::parse(candidate.as_str()).unwrap(),
        )
        .unwrap();
        assert!(matches!(report, Incoming::Available { .. }));
        let older_apply = journal::diagnose(&f.home.host)
            .unwrap()
            .into_iter()
            .find(|d| d.journal_schema == Some(2))
            .unwrap();
        assert!(recovery::preview(&f.home.host, &f.repo_id, &older_apply.transaction_id).is_err());
    }
}

#[test]
fn mixed_apply_and_marked_apply_leave_the_pin_alone_and_remain_recoverable() {
    let Some(f) = Fixture::new() else { return };
    f.pin().approve().execute().unwrap();
    let host = &f.home.host;
    let pinned = fs::read_link(f.target("pin")).unwrap();
    let lock = WriterLock::acquire(host).unwrap();
    fs::remove_file(f.target("live")).unwrap();
    let plan = planner::plan(planner::observe(host, &f.repo, &[], Request::Apply).unwrap());
    let receipt = lifecycle::execute(
        host,
        &lock,
        lifecycle::Approval::from_plan(plan).unwrap(),
        |_| Ok(()),
    )
    .unwrap()
    .unwrap();
    assert_eq!(fs::read_link(f.target("pin")).unwrap(), pinned);
    assert_eq!(
        fs::read_link(f.target("live")).unwrap(),
        f.repo.join("settings")
    );
    let rollback = recovery::preview(host, &f.repo_id, &receipt).unwrap();
    recovery::execute(
        host,
        &lock,
        recovery::Approval::from_preview(rollback).unwrap(),
    )
    .unwrap();
    assert!(!f.target("live").exists());
    let plan = dort_core::batch::plan(
        dort_core::batch::observe(
            host,
            &f.repo,
            &[],
            dort_core::batch::Request::Apply(vec!["live".into(), "pin".into()]),
        )
        .unwrap(),
    );
    let receipt = dort_core::batch::execute(
        host,
        &lock,
        dort_core::batch::Approval::from_plan(plan).unwrap(),
        |_| Ok(()),
    )
    .unwrap()
    .unwrap();
    assert_eq!(fs::read_link(f.target("pin")).unwrap(), pinned);
    assert_eq!(
        fs::read_link(f.target("live")).unwrap(),
        f.repo.join("settings")
    );
    let rollback = recovery::preview(host, &f.repo_id, &receipt).unwrap();
    recovery::execute(
        host,
        &lock,
        recovery::Approval::from_preview(rollback).unwrap(),
    )
    .unwrap();
    assert!(!f.target("live").exists());
    assert_eq!(fs::read_link(f.target("pin")).unwrap(), pinned);
}

#[test]
fn deleted_local_pin_state_does_not_fall_back_to_live() {
    let Some(f) = Fixture::new() else { return };
    f.pin().approve().execute().unwrap();
    let retained = fs::read_link(f.target("pin")).unwrap();
    fs::remove_file(f.target("pin")).unwrap();
    assert!(dort_core::bootstrap::preview(&f.home.host, &f.target("pin"), &f.git).is_err());
    Preview::repair(&f.home.host, &f.repo, "pin")
        .unwrap()
        .approve()
        .execute()
        .unwrap();
    fs::remove_file(&retained).unwrap();
    let plan = planner::plan(planner::observe(&f.home.host, &f.repo, &[], Request::Apply).unwrap());
    assert!(plan.has_blockers());
    assert!(!f.target("pin").exists());
    assert_eq!(fs::read_link(f.target("pin")).unwrap(), retained);
    let pin_state = dort_core::local::repository_state_path(&f.home.host, &f.repo_id)
        .unwrap()
        .join("pins");
    fs::rename(&pin_state, pin_state.with_extension("lost")).unwrap();
    assert!(planner::observe(&f.home.host, &f.repo, &[], Request::Apply).is_err());
    assert_eq!(fs::read_link(f.target("pin")).unwrap(), retained);
}

#[test]
fn rewind_divergence_and_conflicting_retained_bytes_never_replace_the_active_pin() {
    let Some(f) = Fixture::new() else { return };
    let first = f.head(&f.remote);
    f.pin().approve().execute().unwrap();
    f.change("second\n");
    let Incoming::Available { review } = f.fetch().approve().execute().unwrap() else {
        panic!()
    };
    let destination = review.review().pinned_links[0].after.clone();
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir(destination.parent().unwrap()).unwrap();
    fs::set_permissions(
        destination.parent().unwrap(),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    fs::write(&destination, "different private bytes\n").unwrap();
    fs::set_permissions(&destination, fs::Permissions::from_mode(0o400)).unwrap();
    assert!(review.approve().execute().is_err());
    assert_eq!(
        fs::read(&destination).unwrap(),
        b"different private bytes\n"
    );
    assert_eq!(fs::read(f.target("pin")).unwrap(), b"first\n");
    fs::remove_file(&destination).unwrap();
    let Incoming::Available { review } = f.fetch().approve().execute().unwrap() else {
        panic!()
    };
    review.approve().execute().unwrap();
    f.run(&f.remote, &["branch", "rewound", &first]);
    f.run(&f.remote, &["checkout", "-b", "divergent", &first]);
    f.change("divergent\n");
    for branch in ["rewound", "divergent"] {
        let incoming = FetchPreview::prepare(&f.home.host, &f.repo, &f.git, None, Some(branch))
            .unwrap()
            .approve()
            .execute()
            .unwrap();
        assert!(matches!(incoming, Incoming::NeedsAttention { .. }));
        assert_eq!(fs::read(f.target("pin")).unwrap(), b"second\n");
    }
}
