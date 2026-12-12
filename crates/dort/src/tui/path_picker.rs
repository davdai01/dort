use super::local_paths::LocalPaths;
use ratatui::crossterm::event::KeyCode;
use std::{
    ops::Range,
    path::{Component, Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    File,
    Folder,
}

#[derive(Clone, Copy)]
pub(super) enum Base {
    Local,
    Absolute,
    Git,
    Repository,
    Templates,
    Home,
}

pub(super) struct Input {
    pub value: String,
    pub cursor: usize,
    pub base: Base,
    pub kind: Kind,
    pub list: bool,
    pub remote: bool,
}

pub(super) struct Patch {
    pub range: Range<usize>,
    pub text: String,
}

#[derive(Clone, Copy)]
enum Style {
    Absolute,
    Relative,
    Home,
}

struct Scope {
    base: PathBuf,
    home: PathBuf,
    boundary: Option<PathBuf>,
    style: Style,
    kind: Kind,
    list: bool,
}

impl Scope {
    fn resolve(&self, value: &str) -> PathBuf {
        LocalPaths {
            launch: &self.base,
            home: &self.home,
        }
        .resolve(value)
    }

    fn dir_allowed(&self, path: &Path) -> bool {
        self.boundary.as_ref().is_none_or(|boundary| {
            path.starts_with(boundary)
                && !path.components().any(|c| c == Component::ParentDir)
                && boundary
                    .canonicalize()
                    .ok()
                    .zip(path.canonicalize().ok())
                    .is_some_and(|(boundary, actual)| actual.starts_with(boundary))
        })
    }

    fn show(&self, path: &Path) -> Option<String> {
        match self.style {
            Style::Absolute => Some(path.to_str()?.to_owned()),
            Style::Relative => {
                let relative = path.strip_prefix(&self.base).ok().unwrap_or(path);
                Some(if relative.as_os_str().is_empty() {
                    ".".into()
                } else {
                    relative.to_str()?.to_owned()
                })
            }
            Style::Home => {
                if let Ok(relative) = path.strip_prefix(&self.home) {
                    Some(Path::new("~").join(relative).to_str()?.to_owned())
                } else if self.boundary.is_none() {
                    Some(path.to_str()?.to_owned())
                } else {
                    None
                }
            }
        }
    }

    fn entries(&self, directory: &Path, prefix: &str) -> std::io::Result<Vec<Entry>> {
        if !self.dir_allowed(directory) {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        let mut entries = std::fs::read_dir(directory)?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                if !name.starts_with(prefix)
                    || name.chars().any(char::is_control)
                    || (self.list && name.contains(':'))
                {
                    return None;
                }
                let ty = entry.file_type().ok()?;
                let path = entry.path();
                let kind = if ty.is_dir() {
                    Kind::Folder
                } else if ty.is_file() {
                    Kind::File
                } else if ty.is_symlink() && self.boundary.is_none() {
                    let ty = path.metadata().ok()?;
                    if ty.is_dir() {
                        Kind::Folder
                    } else if ty.is_file() {
                        Kind::File
                    } else {
                        return None;
                    }
                } else {
                    return None;
                };
                (self.kind == Kind::File || kind == Kind::Folder).then_some(Entry {
                    name,
                    path,
                    kind,
                })
            })
            .collect::<Vec<_>>();
        entries.sort_unstable_by(|a, b| {
            (a.kind == Kind::File, &a.name).cmp(&(b.kind == Kind::File, &b.name))
        });
        Ok(entries)
    }
}

struct Entry {
    name: String,
    path: PathBuf,
    kind: Kind,
}

pub(super) struct Browser {
    scope: Scope,
    directory: PathBuf,
    range: Range<usize>,
    entries: Vec<Entry>,
    problem: bool,
}

impl Browser {
    fn new(scope: Scope, resolved: PathBuf, range: Range<usize>) -> Self {
        let fallback = scope.boundary.as_ref().unwrap_or(&scope.base);
        let directory = resolved
            .ancestors()
            .find(|path| scope.dir_allowed(path) && path.is_dir())
            .unwrap_or(fallback)
            .to_owned();
        let mut browser = Self {
            scope,
            directory,
            range,
            entries: vec![],
            problem: false,
        };
        browser.refresh();
        browser
    }

    fn refresh(&mut self) {
        match self.scope.entries(&self.directory, "") {
            Ok(entries) => {
                self.entries = entries;
                self.problem = false;
            }
            Err(_) => {
                self.entries.clear();
                self.problem = true;
            }
        }
    }

    fn patch(&self, path: &Path, folder_prefix: bool) -> Option<Patch> {
        let mut text = self.scope.show(path)?;
        if folder_prefix && !text.ends_with('/') {
            text.push('/');
        }
        let valid = !text.chars().any(char::is_control) && !(self.scope.list && text.contains(':'));
        valid.then(|| Patch {
            range: self.range.clone(),
            text,
        })
    }
}

pub(super) struct Matches {
    parent: PathBuf,
    entries: Vec<Entry>,
    patches: Vec<Patch>,
}

pub(super) enum Picker {
    Browser(Browser),
    Matches(Matches),
}

pub(super) enum Completion {
    Patch(Patch),
    Picker(Picker),
}

impl Picker {
    pub fn count(&self) -> usize {
        match self {
            Self::Browser(browser) => browser.entries.len(),
            Self::Matches(matches) => matches.entries.len(),
        }
    }

    pub fn rows(&self) -> Vec<(&str, &str)> {
        let entries = match self {
            Self::Browser(browser) => &browser.entries,
            Self::Matches(matches) => &matches.entries,
        };
        entries
            .iter()
            .map(|entry| {
                (
                    entry.name.as_str(),
                    match entry.kind {
                        Kind::Folder => "Folder",
                        Kind::File => "File",
                    },
                )
            })
            .collect()
    }

    pub fn location(&self) -> &Path {
        match self {
            Self::Browser(browser) => &browser.directory,
            Self::Matches(matches) => &matches.parent,
        }
    }

    pub fn note(&self) -> Option<&'static str> {
        match self {
            Self::Browser(browser) if browser.problem => Some("Cannot open this folder."),
            Self::Browser(browser) if browser.entries.is_empty() => Some("No matching entries."),
            Self::Browser(_) => Some("Up/Down select. Left opens the parent folder."),
            Self::Matches(_) => Some("Up/Down select a match."),
        }
    }

    pub fn browser(&self) -> bool {
        matches!(self, Self::Browser(_))
    }

    pub fn use_folder_label(&self) -> Option<&'static str> {
        let Self::Browser(browser) = self else {
            return None;
        };
        if browser.problem {
            return None;
        }
        Some(match browser.scope.kind {
            Kind::Folder => "Use this folder",
            Kind::File => "Use folder prefix",
        })
    }

    pub fn enter_label(&self, selected: usize) -> Option<&'static str> {
        match self {
            Self::Matches(_) => Some("Complete path"),
            Self::Browser(browser) => Some(match browser.entries.get(selected)?.kind {
                Kind::Folder => "Open folder",
                Kind::File => "Use file",
            }),
        }
    }

    pub fn key(&mut self, key: KeyCode, selected: &mut usize) -> Option<Patch> {
        match self {
            Self::Matches(matches) if key == KeyCode::Enter => {
                Some(matches.patches.remove(*selected))
            }
            Self::Matches(_) => None,
            Self::Browser(browser) => match key {
                KeyCode::Left | KeyCode::Backspace => {
                    if let Some(parent) = browser
                        .directory
                        .parent()
                        .filter(|parent| browser.scope.dir_allowed(parent))
                    {
                        browser.directory = parent.to_owned();
                        browser.refresh();
                        *selected = 0;
                    }
                    None
                }
                KeyCode::Enter | KeyCode::Right => {
                    let entry = browser.entries.get(*selected)?;
                    if entry.kind == Kind::Folder {
                        browser.directory = entry.path.clone();
                        browser.refresh();
                        *selected = 0;
                        None
                    } else if key == KeyCode::Enter {
                        browser.patch(&entry.path, false)
                    } else {
                        None
                    }
                }
                KeyCode::Char(' ') if !browser.problem => {
                    browser.patch(&browser.directory, browser.scope.kind == Kind::File)
                }
                _ => None,
            },
        }
    }
}

impl Input {
    fn token(&self) -> Range<usize> {
        if !self.list {
            return 0..self.value.len();
        }
        let start = self.value[..self.cursor]
            .rfind(':')
            .map_or(0, |index| index + 1);
        let end = self.value[self.cursor..]
            .find(':')
            .map_or(self.value.len(), |index| self.cursor + index);
        start..end
    }

    fn scope(
        &self,
        paths: LocalPaths<'_>,
        repo: Option<&Path>,
        git: Option<&Path>,
    ) -> Option<Scope> {
        let value = &self.value[self.token()];
        let (base, boundary, style) = match self.base {
            Base::Home => (paths.home, Some(paths.home.to_owned()), Style::Home),
            Base::Repository => (repo?, Some(repo?.to_owned()), Style::Relative),
            Base::Templates => (repo?, Some(repo?.join("templates")), Style::Relative),
            Base::Local | Base::Absolute | Base::Git => {
                let base = if matches!(self.base, Base::Git) {
                    git?
                } else {
                    paths.launch
                };
                let style = if Path::new(value).starts_with("~") {
                    Style::Home
                } else if self.remote
                    || matches!(self.base, Base::Absolute)
                    || Path::new(value).is_absolute()
                {
                    Style::Absolute
                } else {
                    Style::Relative
                };
                (base, None, style)
            }
        };
        Some(Scope {
            base: base.to_owned(),
            home: paths.home.to_owned(),
            boundary,
            style,
            kind: self.kind,
            list: self.list,
        })
    }

    pub fn browse(
        &self,
        paths: LocalPaths<'_>,
        repo: Option<&Path>,
        git: Option<&Path>,
    ) -> Option<Picker> {
        let scope = self.scope(paths, repo, git)?;
        let range = self.token();
        let value = &self.value[range.clone()];
        let resolved = if value.is_empty() || self.remote && super::local_paths::remote_url(value) {
            scope.boundary.as_ref().unwrap_or(&scope.base).clone()
        } else {
            scope.resolve(value)
        };
        Some(Picker::Browser(Browser::new(scope, resolved, range)))
    }

    pub fn complete(
        &self,
        paths: LocalPaths<'_>,
        repo: Option<&Path>,
        git: Option<&Path>,
    ) -> Option<Completion> {
        let scope = self.scope(paths, repo, git)?;
        let range = self.token();
        let value = &self.value[range.clone()];
        if value.is_empty()
            || (self.remote && super::local_paths::remote_url(value))
            || self.cursor == range.start
        {
            return None;
        }
        if value == "~" && !matches!(self.base, Base::Repository | Base::Templates) {
            return Some(Completion::Patch(Patch {
                range,
                text: "~/".into(),
            }));
        }
        if matches!(self.base, Base::Templates)
            && "templates/".starts_with(value)
            && value != "templates/"
        {
            return Some(Completion::Patch(Patch {
                range,
                text: "templates/".into(),
            }));
        }
        let before = &self.value[range.start..self.cursor];
        let (parent, leaf) = before
            .rsplit_once('/')
            .map_or(("", before), |(part, leaf)| {
                (&before[..part.len() + 1], leaf)
            });
        let tail = &self.value[self.cursor..range.end];
        let after = tail.find('/').map_or("", |index| &tail[index..]);
        let directory = if parent.is_empty() {
            scope.base.clone()
        } else {
            scope.resolve(parent)
        };
        let entries = scope
            .entries(&directory, leaf)
            .ok()?
            .into_iter()
            .filter(|e| after.is_empty() || e.kind == Kind::Folder)
            .collect::<Vec<_>>();
        let path = Path::new(value);
        let valid_spelling = match scope.style {
            Style::Home => path.starts_with("~") || path.is_absolute(),
            Style::Absolute => self.remote || path.is_absolute(),
            Style::Relative => true,
        };
        let already_complete = self.cursor == range.end
            && valid_spelling
            && entries.iter().any(|entry| {
                entry.name == leaf && (entry.kind == Kind::File || self.remote || self.list)
            });
        if entries.is_empty() || already_complete {
            return None;
        }
        let replacement = range.start..range.end - after.len();
        let unchanged = &self.value[replacement.clone()];
        let patch = |entry: &Entry| -> Option<Patch> {
            let mut text = if matches!(scope.style, Style::Home | Style::Absolute) {
                scope.show(&entry.path)?
            } else {
                format!("{parent}{}", entry.name)
            };
            if after.is_empty() && entry.kind == Kind::Folder {
                text.push('/');
            }
            Some(Patch {
                range: replacement.clone(),
                text,
            })
        };
        if entries.len() == 1 {
            let patch = patch(&entries[0])?;
            return (patch.text != unchanged).then_some(Completion::Patch(patch));
        }
        let shared = common_prefix(entries.iter().map(|entry| entry.name.as_str()));
        if shared.len() > leaf.len() {
            let mut text = format!("{parent}{shared}");
            if matches!(self.base, Base::Home) && !text.starts_with("~/") && !text.starts_with('/')
            {
                text.insert_str(0, "~/");
            }
            return (text != unchanged).then_some(Completion::Patch(Patch {
                range: replacement,
                text,
            }));
        }
        let patches = entries.iter().map(patch).collect::<Option<Vec<_>>>()?;
        Some(Completion::Picker(Picker::Matches(Matches {
            parent: directory,
            entries,
            patches,
        })))
    }
}

fn common_prefix<'a>(mut names: impl Iterator<Item = &'a str>) -> &'a str {
    let mut prefix = names.next().unwrap_or_default();
    for name in names {
        let length = prefix
            .chars()
            .zip(name.chars())
            .take_while(|(a, b)| a == b)
            .map(|(c, _)| c.len_utf8())
            .sum();
        prefix = &prefix[..length];
    }
    prefix
}
