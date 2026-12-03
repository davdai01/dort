use super::*;
use crate::{
    observation::{self, Entry, Kind},
    pins::CommitOid,
    state::PrivateDir,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Endpoint {
    pub remote: String,
    pub branch: String,
    pub source: String,
    #[serde(skip)]
    config: Entry,
    #[serde(skip)]
    local: Option<(Entry, Entry)>,
    #[serde(skip)]
    format: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TreeEntry {
    pub mode: String,
    pub oid: CommitOid,
}

impl Git {
    fn literal_config(
        &self,
        root: &Path,
        bare: bool,
    ) -> Result<(BTreeMap<String, Vec<String>>, Entry)> {
        let dir = if bare {
            root.to_owned()
        } else {
            root.join(".git")
        };
        let config = dir.join("config");
        observation::checked_parent(&config)?;
        let entry = observation::inspect(&config, true)?.stable_parents();
        if entry.kind != Kind::Regular
            || entry.sha256.is_none()
            || entry
                .fingerprint
                .as_ref()
                .is_none_or(|fp| fp.mode & 0o022 != 0)
        {
            return Err(failure(
                "Sync needs a repository with a regular local Git configuration",
            ));
        }
        for name in [
            "commondir",
            "config.worktree",
            "shallow",
            "info/grafts",
            "objects/info/alternates",
            "objects/info/http-alternates",
        ] {
            if observation::inspect(&dir.join(name), false)?.kind != Kind::Missing {
                return Err(failure(
                    "Sync refuses shared Git state, shallow history, grafts or alternate objects",
                ));
            }
        }
        if bare && observation::inspect(&root.join(".git"), false)?.kind != Kind::Missing {
            return Err(failure("Sync expected a bare Git repository"));
        }
        let path = config
            .to_str()
            .ok_or_else(|| failure("Git path must be UTF-8"))?;
        let bytes = self.checked(
            root,
            &[
                "config",
                "--file",
                path,
                "--no-includes",
                "--null",
                "--list",
            ],
        )?;
        let mut values = BTreeMap::<String, Vec<String>>::new();
        for record in records(&bytes)? {
            let (key, value) = text(record)?
                .split_once('\n')
                .unwrap_or((text(record)?, ""));
            let allowed = matches!(
                key,
                "core.repositoryformatversion"
                    | "core.filemode"
                    | "core.bare"
                    | "core.logallrefupdates"
                    | "core.ignorecase"
                    | "core.precomposeunicode"
                    | "core.symlinks"
                    | "core.hookspath"
                    | "extensions.objectformat"
            ) || (!bare
                && (key.starts_with("user.")
                    || key.starts_with("branch.")
                    || key.starts_with("remote.")));
            if !allowed || key.ends_with(".promisor") || key.ends_with(".partialclonefilter") {
                return Err(failure(
                    "Sync refuses unsupported local Git settings, including content filters, includes and custom commands",
                ));
            }
            values.entry(key.into()).or_default().push(value.into());
        }
        if observation::inspect(&config, true)?.stable_parents() != entry {
            return Err(failure("Git configuration changed. Review again."));
        }
        Ok((values, entry))
    }

    fn object_format(&self, root: &Path) -> Result<String> {
        match self
            .checked(root, &["rev-parse", "--show-object-format"])?
            .as_slice()
        {
            b"sha1\n" => Ok("sha1".into()),
            b"sha256\n" => Ok("sha256".into()),
            _ => Err(failure("Unsupported Git object format")),
        }
    }

    pub(crate) fn guard_sync_checkout(&self, root: &Path) -> Result<Entry> {
        let (_, config) = self.literal_config(root, false)?;
        if self.guard_review_inputs(root, false)? != root {
            return Err(failure("Sync needs the physical Git checkout path"));
        }
        Ok(config)
    }

    pub(crate) fn sync_head(&self, root: &Path) -> Result<CommitOid> {
        let oid = self
            .head(root)?
            .ok_or_else(|| failure("Commit the source files before pinning"))?;
        CommitOid::parse(&oid)
    }

    pub(crate) fn endpoint(
        &self,
        root: &Path,
        remote: Option<&str>,
        branch: Option<&str>,
    ) -> Result<Endpoint> {
        self.guard_sync_checkout(root)?;
        let (config, entry) = self.literal_config(root, false)?;
        let one = |key: &str| -> Result<Option<&str>> {
            match config.get(key).map(Vec::as_slice) {
                None => Ok(None),
                Some([value]) => Ok(Some(value)),
                _ => Err(failure(
                    "Git has several values for this remote or upstream. Choose one source.",
                )),
            }
        };
        let head = self.run(root, &["symbolic-ref", "--quiet", "HEAD"])?;
        let current = match head.code {
            Some(0) => text(&head.stdout)?
                .strip_suffix('\n')
                .and_then(|head| head.strip_prefix("refs/heads/")),
            Some(1) => None,
            _ => return Err(failure("Could not determine the Git branch")),
        };
        let upstream = match current {
            Some(name) => one(&format!("branch.{name}.remote"))?,
            None => None,
        };
        let remote = remote.or(upstream).unwrap_or("origin");
        let remote_branch = if Some(remote) == upstream && branch.is_none() {
            match current {
                Some(name) => one(&format!("branch.{name}.merge"))?
                    .and_then(|r| r.strip_prefix("refs/heads/")),
                None => None,
            }
        } else {
            None
        };
        let branch = branch.or(remote_branch).or(current).unwrap_or("main");
        if branch.len() > 255
            || !safe_name(branch)
            || self
                .run(root, &["check-ref-format", &format!("refs/heads/{branch}")])?
                .code
                != Some(0)
        {
            return Err(failure("Choose a valid Git branch name"));
        }
        let source = if Path::new(remote).is_absolute() || remote.starts_with("https://") {
            remote
        } else {
            if !safe_name(remote) || remote == "." {
                return Err(failure(
                    "Choose a configured remote, absolute local Git path or credential-free HTTPS URL",
                ));
            }
            one(&format!("remote.{remote}.url"))?.ok_or_else(|| failure("Git remote not configured. Choose a remote, absolute path or credential-free HTTPS URL."))?
        };
        let local = validate_endpoint(source)?
            .map(|entry| {
                let config = self.guard_file_remote(&entry.path)?;
                Ok::<_, Error>((entry, config))
            })
            .transpose()?;
        Ok(Endpoint {
            remote: remote.into(),
            branch: branch.into(),
            source: source.into(),
            config: entry,
            local,
            format: self.object_format(root)?,
        })
    }

    fn guard_file_remote(&self, root: &Path) -> Result<Entry> {
        // Git's file transport serves the local repository. Inspect that repository's
        // config too, before Git can read its includes or resolve alternate objects.
        let bare = observation::inspect(&root.join(".git"), false)?.kind == Kind::Missing;
        let (_, entry) = self.literal_config(root, bare)?;
        self.guard_local_clone_source(root)?;
        Ok(entry)
    }

    pub(crate) fn fetch_inbox(&self, stage: &Path, endpoint: &Endpoint) -> Result<CommitOid> {
        let format = format!("--object-format={}", endpoint.format);
        self.checked(
            stage,
            &["init", "--bare", "--quiet", "--template=", &format, "."],
        )?;
        if let Some((root, config)) = &endpoint.local
            && self.guard_file_remote(&root.path)? != *config
        {
            return Err(failure(
                "The local Git source configuration changed. Review again.",
            ));
        }
        let mut command = self.transport(stage, &endpoint.source);
        command.args([
            "-c",
            "fetch.fsckObjects=true",
            "-c",
            "core.fsync=all",
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-prune",
            "--no-recurse-submodules",
            "--no-auto-maintenance",
            "--no-write-fetch-head",
            "--",
            &endpoint.source,
            &format!("+refs/heads/{}:refs/dort/incoming", endpoint.branch),
        ]);
        if run_bounded(command, LIMIT, Duration::from_secs(120))?.code != Some(0) {
            return Err(failure(
                "Git fetch failed. Check the remote, branch and access.",
            ));
        }
        let bytes = self.checked(stage, &["rev-parse", "--verify", "refs/dort/incoming"])?;
        let oid = CommitOid::parse(text(&bytes)?.strip_suffix('\n').unwrap_or_default())?;
        self.verify_commit(stage, &oid)?;
        Ok(oid)
    }

    pub(crate) fn verify_inbox(&self, path: &Path, candidate: &CommitOid) -> Result<()> {
        PrivateDir::open(path, false)?
            .ok_or_else(|| failure("Commit was not fetched here. Check incoming first."))?;
        self.literal_config(path, true)?;
        let bytes = self.checked(path, &["rev-parse", "--verify", "refs/dort/incoming"])?;
        if text(&bytes)?.strip_suffix('\n') != Some(candidate.as_str()) {
            return Err(failure(
                "The fetched commit record changed. Check incoming again.",
            ));
        }
        self.verify_commit(path, candidate)
    }

    fn verify_commit(&self, path: &Path, oid: &CommitOid) -> Result<()> {
        let commit = self.exact_object(path, oid, "commit")?;
        let tree = commit
            .split(|byte| *byte == b'\n')
            .next()
            .and_then(|line| line.strip_prefix(b"tree "))
            .ok_or_else(|| failure("Git commit is missing its tree"))?;
        let tree = CommitOid::parse(text(tree)?)?;
        self.exact_object(path, &tree, "tree").map(|_| ())
    }

    fn exact_object(&self, root: &Path, oid: &CommitOid, kind: &str) -> Result<Vec<u8>> {
        use sha2::Digest;
        let bytes = self.checked(root, &["cat-file", kind, oid.as_str()])?;
        let header = format!("{kind} {}\0", bytes.len());
        let actual = if oid.as_str().len() == 40 {
            format!(
                "{:x}",
                sha1::Sha1::new()
                    .chain_update(header)
                    .chain_update(&bytes)
                    .finalize()
            )
        } else {
            format!(
                "{:x}",
                sha2::Sha256::new()
                    .chain_update(header)
                    .chain_update(&bytes)
                    .finalize()
            )
        };
        if actual != oid.as_str() {
            return Err(failure("Git object bytes do not match their exact ID"));
        }
        Ok(bytes)
    }

    pub(crate) fn require_forward(
        &self,
        path: &Path,
        active: &CommitOid,
        candidate: &CommitOid,
    ) -> Result<()> {
        self.verify_commit(path, active).map_err(|_| {
            failure(
                "The inbox does not contain the active commit. Check the branch and its history.",
            )
        })?;
        if self
            .run(
                path,
                &[
                    "merge-base",
                    "--is-ancestor",
                    active.as_str(),
                    candidate.as_str(),
                ],
            )?
            .code
            != Some(0)
        {
            return Err(failure(
                "Incoming history does not advance the active commit. Select a branch that includes it.",
            ));
        }
        Ok(())
    }

    pub(crate) fn sync_tree(
        &self,
        root: &Path,
        oid: &CommitOid,
    ) -> Result<BTreeMap<String, TreeEntry>> {
        self.verify_commit(root, oid)?;
        self.guard_tree(root, oid.as_str())?;
        let bytes = self.tree_entries(root, oid.as_str())?;
        let mut tree = BTreeMap::new();
        for row in records(&bytes)? {
            let (info, path) = text(row)?
                .split_once('\t')
                .ok_or_else(|| failure("Unreadable Git tree entry"))?;
            let (mode, rest) = info
                .split_once(' ')
                .ok_or_else(|| failure("Unreadable Git tree mode"))?;
            let (_, oid) = rest
                .split_once(' ')
                .ok_or_else(|| failure("Unreadable Git tree object"))?;
            if !valid_mode(mode)
                || path.chars().any(char::is_control)
                || (path
                    .split('/')
                    .next_back()
                    .is_some_and(|p| p.eq_ignore_ascii_case(".gitattributes"))
                    && !matches!(mode, "100644" | "100755"))
                || tree
                    .insert(
                        path.into(),
                        TreeEntry {
                            mode: mode.into(),
                            oid: CommitOid::parse(oid)?,
                        },
                    )
                    .is_some()
            {
                return Err(failure(
                    "Unsupported path, mode or duplicate entry in Git tree",
                ));
            }
        }
        Ok(tree)
    }

    pub(crate) fn sync_blob(&self, root: &Path, entry: &TreeEntry) -> Result<Vec<u8>> {
        if !matches!(entry.mode.as_str(), "100644" | "100755") {
            return Err(failure("Pinned sources must be regular Git files"));
        }
        self.exact_object(root, &entry.oid, "blob")
    }
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"/._-".contains(&c))
}

pub(crate) fn validate_endpoint(source: &str) -> Result<Option<Entry>> {
    if let Some(url) = source.strip_prefix("https://") {
        let authority = url.split('/').next().unwrap_or_default();
        if authority.is_empty()
            || authority.contains(['@', '%'])
            || source.contains(['?', '#', '\\'])
            || source.bytes().any(|b| !b.is_ascii_graphic())
        {
            return Err(failure(
                "Use an HTTPS Git URL without credentials, query or fragment",
            ));
        }
        Ok(None)
    } else {
        let path = Path::new(source);
        observation::validate_output_path(path)
            .map_err(|_| failure("Use an HTTPS URL or an absolute local Git path"))?;
        let entry = observation::inspect(path, false)?.stable_parents();
        if entry.kind != Kind::Directory {
            return Err(failure("Choose an accessible local Git directory"));
        }
        Ok(Some(entry))
    }
}
