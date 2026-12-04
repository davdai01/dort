use super::*;
use crate::{
    local::{LocalConfig, RepositoryRegistry},
    platform::{Architecture, Platform},
};
use rustix::io::Errno;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

const SOURCE: &str = "theme = dark\nfont = mono\n";
const MANIFEST: &str = "schema = 1\n\n[[files]]\nid = 'settings'\nmode = 'link'\nsource = 'source'\ntarget = '~/app/file'\n";

struct Fixture {
    host: HostContext,
    repo: PathBuf,
    dest: PathBuf,
}

impl Fixture {
    fn new(root: &Path) -> Self {
        let host = HostContext::new(
            root.join("home"),
            None,
            None,
            Platform::Linux,
            Architecture::X86_64,
        )
        .unwrap();
        let repo = root.join("repo");
        let dest = host.home.join("app/file");
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(repo.join("dort.toml"), MANIFEST).unwrap();
        {
            let lock = WriterLock::acquire(&host).unwrap();
            RepositoryRegistry::register(&host, &lock, &repo).unwrap();
        }
        fs::write(repo.join("source"), SOURCE).unwrap();
        fs::set_permissions(repo.join("source"), fs::Permissions::from_mode(0o640)).unwrap();
        symlink(repo.join("source"), &dest).unwrap();
        Self { host, repo, dest }
    }

    fn template(&self) -> PathBuf {
        self.repo.join("templates/settings.jinja")
    }

    fn approve(&self) -> ConvertApproval {
        Convert::prepare(&self.host, None, "settings", &[])
            .unwrap()
            .approve()
    }

    fn manifest(&self) -> ManagedFile {
        LocalConfig::load(&self.host).unwrap();
        crate::Manifest::parse(&fs::read_to_string(self.repo.join("dort.toml")).unwrap())
            .unwrap()
            .files
            .into_iter()
            .find(|file| file.id == "settings")
            .unwrap()
    }

    fn slot(&self) -> Slot {
        Slot::new(&self.host, &self.repository_id(), "settings", &self.dest).unwrap()
    }

    fn repository_id(&self) -> String {
        LocalConfig::load(&self.host)
            .unwrap()
            .repository_id(&self.repo)
            .unwrap()
            .to_owned()
    }

    fn assert_converted(&self) {
        assert_eq!(fs::read(self.template()).unwrap(), SOURCE.as_bytes());
        assert_eq!(mode(&self.template()), 0o644);
        assert!(fs::symlink_metadata(&self.dest).unwrap().is_file());
        assert_eq!(fs::read(&self.dest).unwrap(), SOURCE.as_bytes());
        assert_eq!(mode(&self.dest), 0o640);
        let mapping = self.manifest();
        assert_eq!(mapping.mode, FileMode::Template);
        assert_eq!(
            mapping.source.as_deref(),
            Some(Path::new("templates/settings.jinja"))
        );
        assert_eq!(mapping.permissions.as_deref(), Some("0640"));
        assert_eq!(
            self.slot().load().unwrap().unwrap().retained.as_deref(),
            Some(self.repo.join("source").as_path())
        );
        assert!(pending_conversion(&self.host).unwrap().is_none());
    }
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o777
}

fn converted(outcome: ConvertOutcome) -> Converted {
    match outcome {
        ConvertOutcome::Converted(converted) => converted,
        other => panic!("expected a conversion, got {other:?}"),
    }
}

#[test]
fn a_reviewed_conversion_keeps_the_source_bytes_and_reports_the_retained_link() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    let review = Convert::prepare(&f.host, None, "settings", &[]).unwrap();
    let review = review.review();
    assert_eq!(review.before, SOURCE);
    assert_eq!(review.after, SOURCE);
    assert_eq!(review.retained, f.repo.join("source"));
    assert_eq!(review.template, Path::new("templates/settings.jinja"));
    assert_eq!(review.folder, Some(Path::new("templates")));
    assert_eq!(review.permissions, "0640");
    assert_eq!(review.template_permissions, "0644");

    let result = converted(f.approve().execute().unwrap());
    assert_eq!(result.destination, f.dest);
    assert_eq!(result.template, f.template());
    assert_eq!(result.retained, f.repo.join("source"));
    assert_eq!(result.permissions, "0640");
    f.assert_converted();
}

#[test]
fn a_source_with_template_syntax_refuses_and_names_the_line() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    fs::write(f.repo.join("source"), "theme = dark\nfont = {{ name }}\n").unwrap();
    let error = Convert::prepare(&f.host, None, "settings", &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains("Line 2"), "{error}");
    assert!(error.contains("{{"), "{error}");
    assert!(fs::symlink_metadata(&f.dest).unwrap().is_symlink());
    assert!(!f.repo.join("templates").exists());
}

#[test]
fn each_partial_boundary_resumes_twice_and_converges() {
    for (boundary, done) in [
        (Boundary::Folder, 0usize),
        (Boundary::TemplateFile, 0),
        (Boundary::Exchanged, 1),
        (Boundary::Mapping, 2),
    ] {
        let root = tempfile::tempdir().unwrap();
        let f = Fixture::new(&root.path().canonicalize().unwrap());
        let outcome = f
            .approve()
            .execute_at(|at| {
                if at == boundary {
                    Err(Errno::IO)
                } else {
                    Ok(())
                }
            })
            .unwrap();
        let ConvertOutcome::NeedsRecovery { completed, .. } = outcome else {
            panic!("{boundary:?} did not need recovery: {outcome:?}");
        };
        assert_eq!(completed.len(), done, "{boundary:?}");
        let reviewed = pending_conversion(&f.host).unwrap().unwrap();
        converted(
            recover_reviewed_conversion(&f.host, &reviewed)
                .unwrap()
                .unwrap(),
        );
        assert!(
            recover_reviewed_conversion(&f.host, &reviewed)
                .unwrap()
                .is_none(),
            "{boundary:?} left a second recovery"
        );
        f.assert_converted();
    }
}

#[test]
fn recovery_refuses_completed_effects_that_changed_before_the_mapping_write() {
    for changed in [
        "missing destination",
        "template bytes",
        "template mode",
        "template type",
        "destination mode",
        "destination bytes",
        "destination type",
        "receipt",
    ] {
        let root = tempfile::tempdir().unwrap();
        let f = Fixture::new(&root.path().canonicalize().unwrap());
        let stopped = f
            .approve()
            .execute_at(|at| {
                if at == Boundary::Mapping {
                    Err(Errno::IO)
                } else {
                    Ok(())
                }
            })
            .unwrap();
        let ConvertOutcome::NeedsRecovery { completed, .. } = stopped else {
            panic!("expected interrupted conversion before testing {changed}");
        };
        assert_eq!(
            completed,
            [ConversionStep::TemplateFile, ConversionStep::Destination]
        );
        match changed {
            "missing destination" => fs::remove_file(&f.dest).unwrap(),
            "template bytes" => fs::write(f.template(), "edited\n").unwrap(),
            "template mode" => {
                fs::set_permissions(f.template(), fs::Permissions::from_mode(0o600)).unwrap()
            }
            "template type" => {
                fs::remove_file(f.template()).unwrap();
                symlink(f.repo.join("source"), f.template()).unwrap();
            }
            "destination mode" => {
                fs::set_permissions(&f.dest, fs::Permissions::from_mode(0o644)).unwrap()
            }
            "destination bytes" => fs::write(&f.dest, "edited\n").unwrap(),
            "destination type" => {
                fs::remove_file(&f.dest).unwrap();
                symlink(f.repo.join("source"), &f.dest).unwrap();
            }
            "receipt" => f
                .slot()
                .replace(DeploymentRecord {
                    deployed: Stamp::new(b"other bytes", Mode(0o640)),
                    retained: Some(f.repo.join("source")),
                    recreation: None,
                })
                .unwrap(),
            _ => unreachable!(),
        }
        let before = pending_conversion(&f.host).unwrap().unwrap();
        let outcome = recover_reviewed_conversion(&f.host, &before)
            .unwrap()
            .unwrap();
        assert!(
            matches!(outcome, ConvertOutcome::NeedsRecovery { .. }),
            "{changed}: {outcome:?}"
        );
        assert_eq!(f.manifest().mode, FileMode::Link, "{changed}");
        assert_eq!(
            pending_conversion(&f.host).unwrap(),
            Some(before),
            "{changed}"
        );
    }
}

#[test]
fn normal_write_gates_refuse_an_interrupted_conversion() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    let stopped = f.approve().execute_at(|_| Err(Errno::IO)).unwrap();
    assert!(matches!(stopped, ConvertOutcome::NeedsRecovery { .. }));
    let lock = WriterLock::acquire(&f.host);
    let journal = journal::ensure_writable(&f.host);
    assert!(
        lock.is_err() && journal.is_err(),
        "lock blocked: {}; journal blocked: {}",
        lock.is_err(),
        journal.is_err()
    );
}

#[test]
fn malformed_conversion_blocks_writes_without_removing_the_record() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    let state = open_locked_state(&f.host).unwrap();
    state.replace(PENDING, "{}").unwrap();
    assert!(pending_conversion(&f.host).is_err());
    assert!(WriterLock::acquire(&f.host).is_err());
    assert!(journal::ensure_writable(&f.host).is_err());
    assert_eq!(state.read(PENDING).unwrap().as_deref(), Some("{}"));
}

#[test]
fn otherwise_identical_intents_require_distinct_recovery_reviews() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    let state = open_locked_state(&f.host).unwrap();
    fs::create_dir(f.repo.join("templates")).unwrap();
    let interrupt = || {
        let outcome = f
            .approve()
            .execute_at(|at| {
                if at == Boundary::TemplateFile {
                    Err(Errno::IO)
                } else {
                    Ok(())
                }
            })
            .unwrap();
        assert!(matches!(outcome, ConvertOutcome::NeedsRecovery { .. }));
        let location = pending_conversion(&f.host).unwrap().unwrap();
        let mut record: serde_json::Value =
            serde_json::from_str(&state.read(PENDING).unwrap().unwrap()).unwrap();
        let id = record
            .as_object_mut()
            .unwrap()
            .remove("transaction")
            .unwrap();
        (location, record, id)
    };
    let (first_review, first_record, first_id) = interrupt();
    clear_pending(&state).unwrap();
    fs::remove_file(f.template()).unwrap();
    let (second_review, second_record, second_id) = interrupt();
    assert_eq!(first_record, second_record);
    assert_ne!(first_id, second_id);
    assert!(matches!(
        recover_reviewed_conversion(&f.host, &first_review),
        Err(Error::Invalid(_))
    ));
    assert_eq!(pending_conversion(&f.host).unwrap(), Some(second_review));
    assert!(fs::symlink_metadata(&f.dest).unwrap().is_symlink());
    assert_eq!(f.manifest().mode, FileMode::Link);
}

#[test]
fn schema_one_conversion_can_still_be_reviewed_and_resumed() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    let stopped = f
        .approve()
        .execute_at(|at| {
            if at == Boundary::Exchanged {
                Err(Errno::IO)
            } else {
                Ok(())
            }
        })
        .unwrap();
    assert!(matches!(stopped, ConvertOutcome::NeedsRecovery { .. }));
    let state = open_locked_state(&f.host).unwrap();
    let mut record: serde_json::Value =
        serde_json::from_str(&state.read(PENDING).unwrap().unwrap()).unwrap();
    record["schema"] = 1.into();
    record
        .as_object_mut()
        .unwrap()
        .remove("transaction")
        .unwrap();
    state.replace(PENDING, &record.to_string()).unwrap();

    let reviewed = pending_conversion(&f.host).unwrap().unwrap();
    assert_eq!(reviewed.completed, [ConversionStep::TemplateFile]);
    converted(
        recover_reviewed_conversion(&f.host, &reviewed)
            .unwrap()
            .unwrap(),
    );
    f.assert_converted();
}

#[test]
fn recovery_keeps_a_terminal_record_if_a_completed_effect_changes() {
    for change in ["missing template", "restored link mapping"] {
        let root = tempfile::tempdir().unwrap();
        let f = Fixture::new(&root.path().canonicalize().unwrap());
        let stopped = f.approve().execute_at(|_| Err(Errno::IO)).unwrap();
        assert!(matches!(stopped, ConvertOutcome::NeedsRecovery { .. }));
        {
            let _lock = WriterLock::acquire_for_generated_recovery(&f.host).unwrap();
            let state = open_locked_state(&f.host).unwrap();
            let (mut intent, slot) = load_pending(&state, &f.host).unwrap().unwrap();
            intent.run(&f.host, &state, &slot, &mut |_| Ok(())).unwrap();
        }
        let reviewed = pending_conversion(&f.host).unwrap().unwrap();
        assert_eq!(reviewed.completed, STEPS);
        let manifest = f.repo.join("dort.toml");
        match change {
            "missing template" => fs::remove_file(f.template()).unwrap(),
            _ => fs::write(&manifest, MANIFEST).unwrap(),
        }
        let before = fs::read(&manifest).unwrap();
        let outcome = recover_reviewed_conversion(&f.host, &reviewed)
            .unwrap()
            .unwrap();
        assert!(
            matches!(outcome, ConvertOutcome::NeedsRecovery { .. }),
            "{change}: {outcome:?}"
        );
        assert_eq!(fs::read(&manifest).unwrap(), before);
        assert_eq!(pending_conversion(&f.host).unwrap(), Some(reviewed));
    }
}

#[test]
fn a_changed_source_refuses_the_stale_approval_and_writes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    let approval = f.approve();
    fs::write(f.repo.join("source"), "theme = light\n").unwrap();
    let error = approval.execute().unwrap_err().to_string();
    assert!(error.contains("review changed"), "{error}");
    assert!(fs::symlink_metadata(&f.dest).unwrap().is_symlink());
    assert!(!f.repo.join("templates").exists());
    assert_eq!(f.manifest().mode, FileMode::Link);
    assert!(pending_conversion(&f.host).unwrap().is_none());
}

#[test]
fn a_foreign_or_unsafe_link_refuses() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    let other = f.repo.join("other");
    fs::write(&other, "elsewhere\n").unwrap();
    fs::remove_file(&f.dest).unwrap();
    symlink(&other, &f.dest).unwrap();
    let error = Convert::prepare(&f.host, None, "settings", &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains("points somewhere else"), "{error}");

    fs::remove_file(&f.dest).unwrap();
    fs::write(&f.dest, "unmanaged\n").unwrap();
    let error = Convert::prepare(&f.host, None, "settings", &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains("is not the managed symlink"), "{error}");
}

#[test]
fn a_template_path_used_by_another_mapping_refuses() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    fs::create_dir_all(f.repo.join("templates")).unwrap();
    fs::write(f.repo.join("templates/settings.jinja"), "shared\n").unwrap();
    fs::write(
        f.repo.join("dort.toml"),
        format!(
            "{MANIFEST}\n[[files]]\nid = 'other'\nmode = 'template'\nsource = 'templates/settings.jinja'\ntarget = '~/app/other'\n"
        ),
    )
    .unwrap();
    let error = Convert::prepare(&f.host, None, "settings", &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains("already used by another mapping"), "{error}");
}

#[test]
fn a_conversion_keeps_every_other_mapping() {
    let root = tempfile::tempdir().unwrap();
    let f = Fixture::new(&root.path().canonicalize().unwrap());
    fs::write(f.repo.join("other"), "other\n").unwrap();
    fs::write(
        f.repo.join("dort.toml"),
        format!("{MANIFEST}\n[[files]]\nid = 'extra'\nmode = 'link'\nsource = 'other'\ntarget = '~/app/extra'\n"),
    )
    .unwrap();
    converted(f.approve().execute().unwrap());
    f.assert_converted();
    let manifest =
        crate::Manifest::parse(&fs::read_to_string(f.repo.join("dort.toml")).unwrap()).unwrap();
    assert_eq!(manifest.files.len(), 2);
    assert_eq!(manifest.files[1].id, "extra");
    assert_eq!(manifest.files[1].mode, FileMode::Link);
    assert_eq!(
        manifest.files[1].source.as_deref(),
        Some(Path::new("other"))
    );
}
