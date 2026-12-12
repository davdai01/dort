use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
pub(super) struct LocalPaths<'a> {
    pub home: &'a Path,
    pub launch: &'a Path,
}

impl LocalPaths<'_> {
    pub fn resolve(self, value: &str) -> PathBuf {
        if value.is_empty() {
            PathBuf::new()
        } else {
            crate::services::resolve_root(Path::new(value), self.launch, self.home)
        }
    }

    pub fn git(self, value: &str, named_remote: bool) -> String {
        if remote_url(value) || (named_remote && !local_remote(value)) || value.is_empty() {
            value.to_owned()
        } else {
            self.resolve(value).to_str().unwrap_or(value).to_owned()
        }
    }

    pub fn expand_home(self, value: &str) -> PathBuf {
        crate::services::expand_home(Path::new(value), self.home)
    }

    pub fn search_dirs(self, value: &str) -> Vec<PathBuf> {
        value
            .split(':')
            .filter(|part| !part.is_empty())
            .map(|part| self.expand_home(part))
            .collect()
    }
}

pub(super) fn remote_url(value: &str) -> bool {
    let head = value.split('/').next().unwrap_or_default();
    head.contains(':') && (value.contains("://") || head.contains('@'))
}

fn local_remote(value: &str) -> bool {
    let path = Path::new(value);
    path.is_absolute() || path.starts_with("~") || path.starts_with(".") || path.starts_with("..")
}
