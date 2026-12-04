use super::workspace::{Region, Scope};
use super::{
    actions::{Data, Output, Pending, Task},
    components::{
        approval::Approval,
        reader::{ReviewScroll, ReviewStage},
    },
    inventory::Page as FilesPage,
    shell::{Action, Form, Overlay, ProfilePicker, Shell},
};
use ratatui::crossterm::event::KeyCode;
use std::path::PathBuf;

mod action_reason;
mod activation;
mod draft;
mod key;
mod output;
mod pointer;
mod selection;

pub(super) use draft::DraftExit;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Files,
    Recovery,
    Checks,
    Git,
    Tools,
}
pub struct Preview {
    pub pending: Pending,
    pub text: String,
    pub reader: ReviewScroll,
}
struct RowClick {
    at: std::time::Instant,
    key: usize,
    page: FilesPage,
    size: (u16, u16),
    row: u16,
}
enum ResultNext {
    Repair(PathBuf),
    Attach,
    RecoverRun,
}

#[derive(Default)]
pub(super) struct ResultState {
    pub(super) message: Option<String>,
    pub(super) receipt: Option<super::task_surfaces::Receipt>,
    pub(super) visible: bool,
    next: Option<ResultNext>,
}

enum WorkState {
    Idle,
    Running { writing: bool, exit_after: bool },
    Quit,
}

pub struct App {
    pub(super) open_secret_editor: Option<(PathBuf, String)>,
    pub(super) open_lazygit: Option<PathBuf>,
    pub appearance: super::appearance::Appearance,
    pub overview_details: bool,
    pub profiles: super::profiles::Page,
    pub more: Option<super::more::More>,
    pub choice: Option<super::choice::Choice>,
    pub motion: super::components::motion::Indicator,
    pub reduced_motion: bool,
    pub tab: Tab,
    pub shell: Shell,
    pub help: Option<super::help::State>,
    pub navigation: super::navigation::State,
    pub repository: Option<PathBuf>,
    pub origin: &'static str,
    pub launch_directory: PathBuf,
    pub git: Result<PathBuf, String>,
    pub git_view: super::git::State,
    pub tools_view: super::tools::State,
    pub form_focus: Option<&'static str>,
    pub(super) draft_exit: Option<DraftExit>,
    pub(super) result: ResultState,
    pub(super) manifest_tool_results: Vec<(String, &'static str)>,
    pub activity: Option<super::task_surfaces::Activity>,
    pub reviewed_activity: Option<super::task_surfaces::Activity>,
    pub failure: Option<super::task_surfaces::Failure>,
    pub write_warning: bool,
    pub data: Option<Data>,
    pub content: super::discover_content::State,
    return_to_discover: bool,
    rediscovering_after_adoption: bool,
    pub files_page: FilesPage,
    pub(super) templates: super::templates::Inventory,
    pub inventory: super::inventory::Inventory,
    pub batch_editor: Option<super::batch_ui::Editor>,
    pub discovery: Option<std::sync::Arc<crate::services::Discovery>>,
    pub candidate_selected: usize,
    pub requested_profiles: Vec<String>,
    pub check: Option<(Box<crate::services::CheckReport>, bool)>,
    pub diagnostics: Option<super::actions::Diagnostics>,
    pub showing_diagnostics: bool,
    pub(super) history: super::recovery::State,
    pub retry: Option<super::actions::Retry>,
    pub selected: usize,
    pub hits: super::input::Hits,
    last_click: Option<RowClick>,
    pub details_scroll: u16,
    viewport: (u16, u16),
    pub preview: Option<Preview>,
    #[cfg(test)]
    pub confirmation: Option<()>,
    work: WorkState,
    pub dry_run: bool,
    preview_only_locked: bool,
    pub status: super::components::StatusText,
    pub interaction_notice: Option<&'static str>,
    pub error: Option<String>,
    pub failed_write: bool,
}
impl App {
    pub fn mouse(
        &mut self,
        event: ratatui::crossterm::event::MouseEvent,
        width: u16,
        height: u16,
    ) -> Option<Task> {
        let task = self.mouse_at(event, width, height, std::time::Instant::now());
        self.sync_git_preview();
        task
    }

    pub(super) fn registered_repository(&self) -> bool {
        self.data
            .as_ref()
            .and_then(|d| d.overview.as_ref())
            .and_then(|o| o.registered)
            == Some(true)
    }
    pub(in crate::tui) fn viewport(&self) -> (u16, u16) {
        self.viewport
    }
    pub(in crate::tui) fn template_repository(&self) -> Option<PathBuf> {
        self.registered_repository()
            .then(|| self.data.as_ref()?.repository.clone())
            .flatten()
    }
    pub(super) fn load_templates(&mut self) -> Option<Task> {
        let root = self.template_repository()?;
        self.templates.open(&root);
        Some(Task::ListTemplates(root))
    }
    pub(super) fn checks_primary(&self) -> Action {
        if self.showing_diagnostics {
            Action::Diagnostics
        } else if self.check.is_some() {
            Action::Refresh
        } else if self
            .data
            .as_ref()
            .and_then(|d| d.repository.as_ref())
            .or(self.repository.as_ref())
            .is_some()
        {
            Action::CheckCurrent
        } else {
            Action::CheckStandalone
        }
    }
    pub fn new(dry_run: bool) -> Self {
        Self {
            appearance: Default::default(),
            overview_details: false,
            profiles: Default::default(),
            more: None,
            choice: None,
            motion: Default::default(),
            reduced_motion: false,
            tab: Tab::Overview,
            shell: Shell::new(),
            help: None,
            navigation: Default::default(),
            interaction_notice: None,
            repository: None,
            origin: "registered active",
            launch_directory: PathBuf::from("/"),
            git: Err("Git unavailable; install Git separately and restart Dort".into()),
            git_view: super::git::State::new(),
            tools_view: Default::default(),
            form_focus: None,
            draft_exit: None,
            result: ResultState::default(),
            manifest_tool_results: vec![],
            activity: None,
            reviewed_activity: None,
            failure: None,
            write_warning: false,
            data: None,
            content: Default::default(),
            return_to_discover: false,
            rediscovering_after_adoption: false,
            files_page: FilesPage::Managed,
            open_secret_editor: None,
            open_lazygit: None,
            templates: Default::default(),
            inventory: Default::default(),
            batch_editor: None,
            discovery: None,
            candidate_selected: 0,
            requested_profiles: vec![],
            check: None,
            diagnostics: None,
            showing_diagnostics: false,
            history: Default::default(),
            retry: None,
            selected: 0,
            hits: Default::default(),
            last_click: None,
            details_scroll: 0,
            viewport: (48, 14),
            preview: None,
            #[cfg(test)]
            confirmation: None,
            work: WorkState::Idle,
            dry_run,
            preview_only_locked: dry_run,
            status: "Loading read-only data...".into(),
            error: None,
            failed_write: false,
        }
    }
    pub(super) fn is_busy(&self) -> bool {
        matches!(self.work, WorkState::Running { .. })
    }

    pub(super) fn is_writing(&self) -> bool {
        matches!(self.work, WorkState::Running { writing: true, .. })
    }

    pub(super) fn exit_requested(&self) -> bool {
        matches!(
            self.work,
            WorkState::Running {
                exit_after: true,
                ..
            }
        )
    }

    pub(super) fn should_quit(&self) -> bool {
        matches!(self.work, WorkState::Quit)
    }

    pub(super) fn request_quit(&mut self) {
        self.git_view.discard_preview();
        if let WorkState::Running { exit_after, .. } = &mut self.work {
            *exit_after = true;
            self.status =
                "Exit requested; waiting for the active worker. Approved writes run to completion."
                    .into();
        } else {
            self.work = WorkState::Quit;
        }
    }

    pub fn start(&mut self, writing: bool) {
        self.hits.invalidate_review();
        self.motion.reset();
        self.last_click = None;
        self.hits.clear();
        self.details_scroll = 0;
        self.failed_write = false;
        self.failure = None;
        self.work = WorkState::Running {
            writing,
            exit_after: self.exit_requested(),
        };
        self.status = if writing {
            "Executing approved operation; quit waits for completion."
        } else {
            "Reading..."
        }
        .into();
        super::discover_content::sync(self, self.viewport.0, self.viewport.1);
    }
    pub(super) fn complete_task(&mut self, result: dort_core::Result<Output>) -> Option<Task> {
        if !self.is_writing()
            && let Err(error) = &result
            && let Some(text) = super::actions::input_problem(error)
            && self.show_input_problem(text)
        {
            return self.complete(Ok(Output::InputRejected));
        }
        self.complete(super::actions::present(result))
    }

    fn show_input_problem(&mut self, text: String) -> bool {
        if let Some(Overlay::Form(form)) = self.shell.overlay {
            self.shell.form_details = false;
            if let Some(draft) = &mut self.shell.configuration {
                draft.feedback = None;
            }
            self.shell.form_feedback = Some((form, text));
        } else if let Some(Overlay::Profiles(picker)) = &mut self.shell.overlay {
            picker.problem = Some(text);
        } else if let Some(editor) = &mut self.batch_editor
            && editor.open
        {
            editor.problem = Some(text);
        } else if self.tab == Tab::Tools && self.tools_view.declaration_open {
            self.tools_view.declaration.failure = Some(text);
        } else if self.tab == Tab::Tools && self.tools_view.manifest_open {
            self.tools_view.declared.clear_reviews();
            self.tools_view.manifest_error = Some(text);
        } else {
            return false;
        }
        true
    }

    pub fn complete(&mut self, result: Result<Output, String>) -> Option<Task> {
        let (result, recovery) = match result {
            Ok(Output::RecoveryRequired(blocker)) => (Err(blocker.to_string()), Some(blocker)),
            other => (other, None),
        };
        let blocked = recovery.is_some();
        if let Ok(Output::DiscoverContent(report)) = result {
            self.content.accept(report);
            return None;
        }
        if let Ok(Output::TemplatePreview(path, source)) = result {
            self.templates
                .accept_preview(path, source.map(|source| *source));
            return None;
        }
        if let Ok(Output::GitPreview(report)) = result {
            self.sync_git_preview();
            self.git_view.accept_preview(report);
            return None;
        }
        self.last_click = None;
        if let Ok(Output::DiscoveryTree(report)) = result {
            if super::discovery_tree::accept(self, report) {
                self.clamp_file_selection();
            }
            return None;
        }
        self.hits.invalidate_review();
        let writing = self.is_writing();
        let activity = self.activity.take();
        self.failed_write = (writing || blocked) && result.is_err();
        self.work = if self.exit_requested() || self.should_quit() {
            WorkState::Quit
        } else {
            WorkState::Idle
        };
        if result.is_ok() {
            self.retry = None;
        }
        if !matches!(&result, Ok(Output::Data(_) | Output::History { .. })) {
            self.result.next = None;
        }
        let task = match result {
            Ok(Output::ToolsInstalledPreview(preview)) => {
                self.accept_tools_installed_preview(preview)
            }
            Ok(Output::ToolsInstalled(current)) => self.accept_tools_installed(current),
            Ok(Output::ToolsCheckPreview(preview)) => self.accept_tools_check_preview(preview),
            Ok(Output::ToolsChecked(checked)) => self.accept_tools_checked(checked),
            Ok(Output::ToolsMissingPreview(preview)) => self.accept_tools_missing_preview(preview),
            Ok(Output::ToolsMissingInstalled(installed)) => {
                self.accept_tools_missing_installed(installed)
            }
            Err(error) => {
                if self.tools_view.install_open
                    && matches!(
                        self.tools_view.installation.mode,
                        super::tools_install::Mode::LoadingClose
                    )
                {
                    self.tools_view.installation.preparation_failed(&error);
                }
                self.return_to_discover = false;
                self.rediscovering_after_adoption = false;
                self.failure = Some(super::task_surfaces::Failure {
                    cause: error.clone(),
                    activity,
                    recovery,
                });
                self.write_warning |= writing && !blocked;
                self.result.visible = false;
                self.git_view.failed();
                self.details_scroll = 0;
                self.status = if blocked {
                    error.clone().into()
                } else if writing {
                    format!(
                        "Error: {error}\nA failed write may leave partial effects. Inspect Recovery; nothing is automatically undone."
                    ).into()
                } else {
                    format!("Not completed: {error}\nEsc returns to the previous screen.").into()
                };
                self.preview = None;
                if writing {
                    self.retry = None;
                }
                self.error = Some(self.status.to_string());
                None
            }
            Ok(
                Output::DiscoverContent(_)
                | Output::DiscoveryTree(_)
                | Output::GitPreview(_)
                | Output::TemplatePreview(..)
                | Output::RecoveryRequired(_),
            ) => unreachable!(),
            Ok(Output::Secrets(mut page)) => {
                if let Some(Overlay::Secrets(previous)) = &self.shell.overlay {
                    page.restore_selection(previous);
                }
                self.shell.overlay = Some(Overlay::Secrets(page));
                self.status = "".into();
                None
            }
            Ok(Output::SecretSaved(result)) => {
                if matches!(
                    result.operation,
                    dort_core::secrets::SecretOperation::Edit
                        | dort_core::secrets::SecretOperation::Import
                ) && let Some(Overlay::Secrets(page)) = &mut self.shell.overlay
                {
                    page.mark_selected_saved();
                }
                self.result.message = Some(crate::services::secrets::receipt(&result));
                self.status = "".into();
                self.result.visible = true;
                None
            }
            Ok(Output::LocalInputs(id, rows)) => {
                self.shell.local_inputs = Some(super::local_inputs::Panel::new(id, rows));
                self.shell.form_feedback = None;
                self.shell.overlay = Some(Overlay::Form(Form::LocalInputs));
                self.status = "".into();
                None
            }
            Ok(Output::LocalInputSaved(changed)) => {
                self.draft_exit = None;
                self.shell.back();
                self.result.receipt = None;
                self.result.visible = true;
                self.details_scroll = 0;
                self.result.message = Some(format!(
                    "{}\nPreview the generated file to see its output.",
                    if changed {
                        "Local settings saved on this machine."
                    } else {
                        "Local input unchanged."
                    },
                ));
                self.status = "".into();
                None
            }
            Ok(Output::TemplateList(rows)) => {
                self.templates.replace(rows);
                self.status = "".into();
                None
            }
            Ok(Output::DraftSources(rows)) => {
                self.open_source_choice(rows);
                self.status = "".into();
                None
            }
            Ok(Output::DraftSource(path, source)) => {
                let draft = self.shell.generated.as_mut()?;
                if draft.set_source_text(&path.display().to_string(), source.text().to_owned()) {
                    self.shell.form_feedback = None;
                }
                self.status = "".into();
                None
            }
            Ok(Output::TemplateSource(source)) => {
                self.shell.template_file = Some(super::templates::Screen::view(*source));
                self.shell.overlay = Some(Overlay::Form(Form::TemplateFile));
                self.status = "".into();
                None
            }
            Ok(Output::TemplateWritten(outcome, rows)) => {
                self.clear_template_form();
                self.shell.back();
                self.result.receipt = None;
                self.result.visible = true;
                self.details_scroll = 0;
                let mut text = crate::services::template_files::outcome(&outcome);
                match rows {
                    Ok(rows) => self.templates.replace(rows),
                    Err(error) => {
                        self.templates.replace(Vec::new());
                        text.push_str(&format!("\nCould not refresh template files: {error}\n"));
                    }
                }
                self.result.message = Some(text);
                self.status = match &outcome {
                    dort_core::template_files::Outcome::NeedsAttention { .. } => {
                        "Template change needs attention"
                    }
                    dort_core::template_files::Outcome::Deleted(_) => "Template file deleted",
                    _ => "Template change finished",
                }
                .into();
                None
            }
            Ok(Output::Generated(preview)) => {
                self.shell.overlay = Some(Overlay::Generated(Box::new(
                    super::generated::Report::new(&preview),
                )));
                self.status = "".into();
                None
            }
            Ok(Output::ComposeFinished(outcome)) => self.accept_compose(*outcome),
            Ok(Output::GeneratedDeployed(result)) => self.accept_generated_deployment(result),
            Ok(Output::GeneratedUpdated(outcome)) => self.accept_generated_update(outcome),
            Ok(Output::ConversionDone(outcome)) => self.accept_conversion(outcome),
            Ok(Output::GeneratedDeleted(removal, backup)) => {
                self.accept_generated_delete(removal, backup)
            }
            Ok(Output::History {
                rows,
                error,
                generated_recovery,
                conversion_recovery,
            }) => self.accept_history(rows, error, generated_recovery, conversion_recovery),
            Ok(Output::Diagnostics(report)) => self.accept_diagnostics(report),
            Ok(Output::HostValues(values)) => self.accept_host_values(values),
            Ok(Output::ToolAttempts(result)) => self.accept_tool_attempts(result),
            Ok(Output::ToolClosePreview(preview)) => self.accept_tool_close_preview(preview),
            Ok(Output::ToolClosed(result)) => self.accept_tool_closed(result),
            Ok(Output::ToolsSettingsDetected(editor)) => {
                self.accept_tools_settings_detected(editor)
            }
            Ok(Output::ToolsSettingsSaved { preview_only }) => {
                self.accept_tools_settings_saved(preview_only)
            }
            Ok(Output::ToolSettingsRejected(text)) => {
                self.tools_view.settings.error = Some(text);
                self.status = "".into();
                None
            }
            Ok(Output::Git(report)) => self.accept_git(report),
            Ok(Output::Versions(report)) => {
                self.shell.overlay = Some(Overlay::Versions {
                    report,
                    selected: 0,
                });
                None
            }
            Ok(Output::Cleanup(outcome)) => {
                self.shell.back();
                self.result.receipt = None;
                self.result.message = Some(outcome.human());
                self.result.visible = true;
                self.details_scroll = 0;
                self.status = if outcome.failure.is_some() {
                    "Cleanup stopped"
                } else {
                    "Cleanup complete"
                }
                .into();
                None
            }
            Ok(Output::Incoming(incoming)) => {
                self.shell.back();
                match incoming {
                    dort_core::sync::Incoming::Available { review } => self.accept_preview(
                        Pending::Sync(crate::services::sync::Preview::Change(review)),
                    ),
                    other => {
                        self.result.message = Some(other.human());
                        self.result.visible = true;
                        self.details_scroll = 0;
                        None
                    }
                }
            }
            Ok(Output::Data(data)) => self.accept_data(data),
            Ok(Output::Checked { report, standalone }) => {
                self.manifest_tool_results.clear();
                self.accept_checked(report, standalone)
            }
            Ok(Output::ManifestChecked {
                report,
                standalone,
                tools,
            }) => {
                self.manifest_tool_results = tools;
                self.accept_checked(report, standalone)
            }
            Ok(Output::Profiles {
                report,
                requested,
                standalone,
                apply,
            }) => self.accept_profiles(report, requested, standalone, apply),
            Ok(Output::Discovery(discovery)) => self.accept_discovery(discovery),
            Ok(Output::Selected(repository, data)) => self.accept_selected(repository, data),
            Ok(Output::IgnoredPaths(paths)) => self.accept_ignored_paths(paths),
            Ok(Output::Preview(Pending::ToolDeclaration(_)))
                if self.tab != Tab::Tools
                    || !self.tools_view.declaration_open
                    || self.should_quit() =>
            {
                None
            }
            Ok(Output::Preview(pending)) => self.accept_preview(pending),
            Ok(Output::MappingUnchanged) => {
                if matches!(self.shell.overlay, Some(Overlay::Form(Form::Generated))) {
                    self.shell.form_feedback = Some((
                        Form::Generated,
                        "No changes. Press Esc to return, or edit the template or its inputs."
                            .into(),
                    ));
                } else if let Some(draft) = &mut self.shell.configuration {
                    draft.feedback = Some(("No changes to this mapping.".into(), false));
                }
                self.status = "".into();
                None
            }
            Ok(Output::InputRejected) => {
                self.status = "".into();
                None
            }
            Ok(Output::EnvironmentRecord(run)) => {
                self.result.receipt = None;
                self.result.next = run
                    .as_ref()
                    .filter(|run| !run.abandoned() && !run.complete())
                    .map(|_| ResultNext::RecoverRun);
                self.result.message = Some(run.map_or_else(
                    || "No environment run for this repository.".into(),
                    |run| run.human(),
                ));
                self.result.visible = true;
                self.details_scroll = 0;
                self.status = "Latest environment run for the selected repository.".into();
                None
            }
            Ok(Output::EnvironmentRun(run)) => {
                self.result.receipt = None;
                if !run.abandoned() && !run.complete() {
                    self.result.next = Some(ResultNext::RecoverRun);
                }
                self.result.message = Some(run.human());
                self.result.visible = true;
                self.details_scroll = 0;
                self.status = if run.abandoned() {
                    "Environment run abandoned. Completed effects were kept.".into()
                } else if run.complete() {
                    "Environment completed.".into()
                } else {
                    "Environment stopped. Review the run record before resuming.".into()
                };
                self.tools_view.declared.invalidate();
                None
            }
            Ok(Output::RepairDraft(draft)) => {
                self.shell.repair = Some(super::configuration::RepairEditor::new(*draft));
                self.shell.overlay = Some(Overlay::Form(Form::Repair));
                self.form_focus = Some("manifest repair");
                self.status =
                    "Edit the draft, then review the diff. Nothing has been saved.".into();
                None
            }
            Ok(Output::CloneNeedsRepair { repository, reason }) => {
                self.shell.back();
                self.result.receipt = None;
                self.result.message = Some(format!(
                    "Clone kept at {repository:?}.\n\n{reason}\n\nRepair dort.toml before attaching the repository."
                ));
                self.result.next = Some(ResultNext::Repair(repository));
                self.result.visible = true;
                self.details_scroll = 0;
                self.status = "Cloned. The manifest needs repair.".into();
                None
            }
            Ok(Output::ManifestRepaired(backup)) => {
                if let Some(draft) = self.shell.repair.take() {
                    self.shell.init_draft = draft.repository().display().to_string();
                }
                self.shell.back();
                self.result.receipt = None;
                self.result.message = Some(format!(
                    "Saved repaired manifest. The folder is still unregistered.\n\nPrivate backup: {backup:?}\n\nReview Create/attach for this exact folder to register it."
                ));
                self.result.visible = true;
                self.details_scroll = 0;
                self.status = "Manifest repaired. Review attaching the repository next.".into();
                self.result.next = Some(ResultNext::Attach);
                None
            }
            Ok(Output::Completed(completion)) => self.accept_completed(completion, activity),
        };
        if task.is_some() {
            return task;
        }
        self.hits.clear();
        None
    }
    fn workspace_region(&self, scope: Scope) -> Option<Region> {
        if let Some(overlay) = &self.shell.overlay {
            return match (scope, overlay) {
                (Scope::Ignored, Overlay::Ignored { .. })
                | (Scope::Repositories, Overlay::Repositories { .. })
                | (Scope::Profiles, Overlay::Profiles(_))
                | (Scope::Versions, Overlay::Versions { .. }) => {
                    Some(Region::from_details(self.shell.picker_details))
                }
                _ => None,
            };
        }
        match scope {
            Scope::Recovery if self.tab == Tab::Recovery => Some(self.history.region),
            Scope::Files(page) if self.tab == Tab::Files && self.files_page == page => {
                Some(if self.inventory.details || self.content.focused {
                    Region::Details
                } else {
                    Region::Queue
                })
            }
            Scope::Git if self.tab == Tab::Git && !self.git_view.editing_root => {
                Some(self.git_view.region)
            }
            scope if self.tab == Tab::Tools && self.tools_view.workspace_visible() => match scope {
                Scope::DeclaredTools if self.tools_view.landing() => {
                    Some(Region::from_details(self.tools_view.declared_details))
                }
                Scope::InstalledTools if self.tools_view.installed_open => {
                    Some(Region::from_details(self.tools_view.installed.details))
                }
                Scope::InstallAttempts if self.tools_view.install_open => {
                    Some(Region::from_details(self.tools_view.installation.details))
                }
                _ => None,
            },
            _ => None,
        }
    }
    fn focus_workspace(&mut self, scope: Scope, region: Region) {
        if self.workspace_region(scope).is_some() {
            match scope {
                Scope::Recovery => self.history.region = region,
                Scope::Ignored | Scope::Repositories | Scope::Profiles | Scope::Versions => {
                    self.shell.picker_details = region == Region::Details
                }
                Scope::Files(page) => {
                    self.inventory.details = region == Region::Details;
                    self.content.focused = page == FilesPage::Discover
                        && self.content.available()
                        && self.inventory.details;
                }
                Scope::Git => self.git_view.region = region,
                Scope::DeclaredTools => {
                    self.tools_view.declared_details = region == Region::Details
                }
                Scope::InstalledTools => {
                    self.tools_view.installed.details = region == Region::Details
                }
                Scope::InstallAttempts => {
                    self.tools_view.installation.details = region == Region::Details
                }
            }
        }
    }
    pub fn resize(&mut self, width: u16, height: u16) {
        if self.viewport != (width, height) {
            self.last_click = None;
            self.hits.clear();
        }
        if self.hits.size() != (width, height) {
            self.hits.invalidate_review();
            self.hits.invalidate_workspace();
        }
        self.viewport = (width, height);
        if width < 48 || height < 14 {
            self.more = None;
            self.choice = None;
            self.git_view.discard_preview();
            self.tools_view.shrink();
        }
        super::discover_content::sync(self, width, height);
    }
    fn replace_data(&mut self, data: Data) {
        let saved_template = self.inventory.saved_template.take().and_then(|id| {
            data.files
                .iter()
                .position(|row| row.0 == id)
                .filter(|&i| data.is_template(i))
        });
        let previous_template = self.data.as_ref().and_then(|old| {
            let index = self.inventory.generated_selected;
            let row = old.files.get(index).filter(|_| old.is_template(index))?;
            data.files.iter().position(|next| next.0 == row.0)
        });
        self.inventory.generated_selected = saved_template
            .or(previous_template)
            .unwrap_or(self.inventory.generated_selected);
        let old_id = self.data.as_ref().and_then(|old| match self.tab {
            Tab::Files => old.files.get(self.selected).map(|row| row.0.clone()),
            Tab::Recovery => old
                .history
                .get(self.selected)
                .map(|row| format!("{}:{}", row.repository_id, row.transaction_id)),
            _ => None,
        });
        let had_selection = old_id.is_some();
        let position = old_id.and_then(|id| match self.tab {
            Tab::Files => data.files.iter().position(|row| row.0 == id),
            Tab::Recovery => data
                .history
                .iter()
                .position(|row| format!("{}:{}", row.repository_id, row.transaction_id) == id),
            _ => None,
        });
        if had_selection && position.is_none() {
            self.status = "Selected item disappeared; showing the nearest remaining row.".into();
        }
        // Only a successful full inventory establishes that a marked ID is gone.
        // Display filters and unavailable observations must preserve valid marks.
        if data.repository.is_some() && data.files_error.is_none() {
            let ids: std::collections::BTreeSet<_> = data
                .files
                .iter()
                .enumerate()
                .filter(|(i, _)| !data.is_template(*i))
                .map(|(_, (id, _))| id.as_str())
                .collect();
            self.inventory
                .managed_marks
                .retain(|id| ids.contains(id.as_str()));
        }
        let git_default = data.repository.clone().or(self.repository.clone());
        if self.git_view.follows_files && self.git_view.root != git_default {
            self.git_view.scope_changed();
            self.git_view.root = git_default;
        }
        self.profiles.selected = self
            .selected_profile()
            .and_then(|old| {
                data.profile_rows
                    .iter()
                    .position(|row| row.name == old.name)
            })
            .unwrap_or(self.profiles.selected)
            .min(data.profile_rows.len().saturating_sub(1));
        self.data = Some(data);
        if self.tab == Tab::Files
            && self.files_page == FilesPage::Generated
            && let Some(index) = saved_template
            && !self.visible_file_rows().contains(&index)
        {
            self.inventory
                .search_mut(FilesPage::Generated)
                .query
                .clear();
        }
        self.selected = position
            .unwrap_or(self.selected)
            .min(self.row_count().saturating_sub(1));
        self.clamp_file_selection();
        self.clamp_history_selection();
    }
    fn open_help(&mut self) {
        self.help = Some(super::help::State::open(self));
        super::discover_content::sync(self, self.viewport.0, self.viewport.1);
    }
    pub(super) fn result_action(&self, code: KeyCode) -> Option<Action> {
        match (&self.result.next, code) {
            (Some(ResultNext::Repair(_)), KeyCode::Char('m')) => Some(Action::RepairClone),
            (Some(ResultNext::Attach), KeyCode::Char('a')) => Some(Action::AttachRepaired),
            (Some(ResultNext::RecoverRun), KeyCode::Char('s')) => Some(Action::EnvironmentResume),
            (Some(ResultNext::RecoverRun), KeyCode::Char('x')) => Some(Action::EnvironmentAbandon),
            _ => None,
        }
    }

    pub(super) fn finish_template_edit(&mut self, result: dort_core::Result<String>) {
        if matches!(self.form_page(), Some("generated file" | "template file")) {
            self.form_focus = self.form_page();
            self.shell.finish_template_edit(result);
        }
    }
    pub(super) fn form_page(&self) -> Option<&'static str> {
        if self.help.is_some()
            || self.more.is_some()
            || self.choice.is_some()
            || self.draft_exit.is_some()
            || self.is_busy()
            || self.error.is_some()
            || self.result.visible
            || self.preview.is_some()
        {
            return None;
        }
        if let Some(Overlay::Form(form)) = self.shell.overlay {
            if self.shell.form_details {
                return None;
            }
            return Some(match form {
                Form::Adopt => "adopt",
                Form::Check => "check",
                Form::Choose => "choose",
                Form::Init => "init",
                Form::Clone => "clone",
                Form::Incoming => "incoming Git settings",
                Form::Configure => "configuration",
                Form::Repair => "manifest repair",
                Form::Generated => "generated file",
                Form::TemplateFile => {
                    self.shell.template_file.as_ref()?.draft()?;
                    "template file"
                }
                Form::LocalInputs if self.shell.local_inputs.as_ref()?.editing() => "local inputs",
                Form::LocalInputs => return None,
                Form::KeepId => "keep",
                Form::RemoveId => "remove",
            });
        }
        if self
            .batch_editor
            .as_ref()
            .is_some_and(|e| e.open && e.item_form && !e.details)
        {
            return Some("batch item");
        }
        if self.tab == Tab::Git && self.git_view.editing_root && self.git_view.text_entry() {
            return Some("git scope");
        }
        if self.tab != Tab::Tools {
            return None;
        }
        let tools = &self.tools_view;
        if tools.install_open
            && tools.installation.text_entry()
            && matches!(
                tools.installation.mode,
                super::tools_install::Mode::CloseInputs
            )
        {
            return Some("installation");
        }
        if tools.declaration_open
            && tools.declaration.change != Some(dort_core::tools::declaration::Change::Remove)
        {
            return Some("declaration");
        }
        if tools.settings_open {
            return Some("tool settings");
        }
        if tools.manifest_open {
            return Some("tool check manifest");
        }
        None
    }
    pub(super) fn form_has_focus(&self) -> bool {
        self.form_page()
            .is_none_or(|owner| self.form_focus == Some(owner))
    }
    fn focus_first_field(&mut self) {
        self.shell.scroll = 0;
        match self.form_page() {
            Some("choose" | "init" | "clone") => self.shell.path_focused = 0,
            Some("check") => self.shell.manifest_focused = 0,
            Some("keep" | "remove") => self.shell.unmanage_focused = 0,
            Some("adopt") => self.shell.adoption.focused = 0,
            Some("batch item") => {
                if let Some(editor) = &mut self.batch_editor {
                    editor.focused = editor.item * super::shell::AdoptionDraft::FIELDS;
                }
            }
            Some("declaration") => {
                self.tools_view.declaration.focus = self
                    .tools_view
                    .declaration
                    .controls()
                    .first()
                    .copied()
                    .unwrap_or(1)
            }
            Some("installation") => self.tools_view.installation.focus = 0,
            Some("tool settings") => self.tools_view.settings.focus = 0,
            _ => (),
        }
    }
    pub fn text_entry(&self) -> bool {
        self.form_has_focus()
            && (self
                .batch_editor
                .as_ref()
                .is_some_and(|e| e.open && e.item_form && !e.details)
                || self.shell.text_entry()
                || (self.tab == Tab::Git && self.git_view.text_entry())
                || (self.tab == Tab::Tools && self.tools_view.text_entry())
                || (self.tab == Tab::Recovery && self.history.search.editing)
                || (self.shell.overlay.is_none()
                    && self.tab == Tab::Files
                    && self.inventory.search(self.files_page).editing))
    }
    pub fn discovering(&self) -> bool {
        self.files_page == FilesPage::Discover
    }
    pub(super) fn can_switch_scope(&self) -> bool {
        if self.template_form().is_some() {
            return self
                .data
                .as_ref()
                .is_some_and(|data| data.overview.is_some())
                && self.navigation_block().is_none()
                && !self.key_text_entry();
        }
        self.data
            .as_ref()
            .is_some_and(|data| data.overview.is_some())
            && self.dialog_title().is_none()
            && !self.is_busy()
            && self.error.is_none()
            && self.preview.is_none()
            && !self.result.visible
            && self.shell.overlay.is_none()
            && !self.text_entry()
            && self.batch_editor.as_ref().is_none_or(|editor| !editor.open)
            && (self.tab != Tab::Tools
                || self.tools_view.workspace_visible() && !self.tools_view.installed_open)
            && (self.tab != Tab::Recovery || self.history.region == Region::Queue)
            && (self.tab != Tab::Checks
                || self
                    .check
                    .as_ref()
                    .is_none_or(|(_, standalone)| !standalone))
            && (self.tab != Tab::Git || self.git_view.follows_files && !self.git_view.editing_root)
    }

    pub(super) fn environment_review_open(&self) -> bool {
        self.preview
            .as_ref()
            .is_some_and(|review| matches!(review.pending, Pending::Environment(_)))
    }

    pub(super) fn environment_can_check(&self) -> bool {
        self.preview.as_ref().is_some_and(
            |review| matches!(&review.pending, Pending::Environment(plan) if plan.has_tools()),
        )
    }

    fn reset_repository_scope(&mut self) {
        self.manifest_tool_results.clear();
        self.profiles = Default::default();
        self.tools_view.declared.invalidate();
        self.git_view.discard_preview();
        if self.git_view.follows_files {
            self.git_view.scope_changed();
            self.git_view.root = None;
        }
        self.inventory.group = None;
        self.inventory.managed_marks.clear();
        self.inventory.generated_selected = 0;
        self.inventory.saved_template = None;
        // Adoption paths/drafts are retained; the new root is freshly core-validated.
        if let Some(editor) = &mut self.batch_editor {
            editor.open = false;
        }
        self.requested_profiles.clear();
        if self
            .check
            .as_ref()
            .is_some_and(|(_, standalone)| !standalone)
        {
            self.check = None;
        }
        self.preview = None;
    }
    fn check_task(&mut self, standalone: bool, profiles: bool) -> Option<Task> {
        let manifest = if standalone {
            if self.shell.manifest_draft.is_empty() {
                self.shell.overlay = Some(Overlay::Form(Form::Check));
                self.shell.form_feedback =
                    Some((Form::Check, "Enter the standalone manifest path.".into()));
                self.status = "Manifest path required; draft retained.".into();
                return None;
            }
            Some(crate::services::resolve_root(
                std::path::Path::new(&self.shell.manifest_draft),
                &self.launch_directory,
            ))
        } else {
            None
        };
        let requested = if standalone {
            self.shell.check_profiles.clone()
        } else {
            self.requested_profiles.clone()
        };
        Some(if profiles {
            Task::Profiles {
                manifest,
                requested,
                apply: false,
            }
        } else {
            Task::Check {
                manifest,
                requested,
            }
        })
    }
    pub(super) fn sync_git_preview(&mut self) {
        self.git_view.sync_preview(
            self.tab == Tab::Git
                && self.git.is_ok()
                && !self.is_busy()
                && !self.should_quit()
                && !self.exit_requested()
                && self.error.is_none()
                && self.shell.overlay.is_none()
                && !self.result.visible
                && self.preview.is_none()
                && self.viewport.0 >= 48
                && self.viewport.1 >= 14,
        );
    }
    pub(super) fn next_git_preview(&mut self) -> Option<Task> {
        if self.help.is_some() || self.choice.is_some() || self.more.is_some() {
            return None;
        }
        self.git_view.next_preview(self.git.as_ref().ok()?.clone())
    }
    pub(super) fn git_task(&mut self) -> Option<Task> {
        self.go_tab(Tab::Git);
        let root = if self.git_view.follows_files {
            self.data
                .as_ref()
                .and_then(|d| d.repository.clone())
                .or(self.repository.clone())
        } else {
            self.git_view.root.clone()
        };
        let Some(root) = root else {
            self.git_view.editing_root = true;
            self.status = "Choose an independent Git root for this session.".into();
            return None;
        };
        match &self.git {
            Ok(executable) => Some(self.git_view.request(root, executable.clone())),
            Err(error) => {
                self.failure = None;
                self.failed_write = false;
                self.error = Some(format!(
                    "{error}\nInstall Git separately and restart Dort. Git root draft retained."
                ));
                None
            }
        }
    }
    fn refresh_task(&self) -> Task {
        if self.tab == Tab::Files && self.discovering() {
            Task::Discover
        } else if self.tab == Tab::Recovery {
            Task::History
        } else if self.tab == Tab::Checks && self.showing_diagnostics {
            Task::Diagnostics
        } else if self.tab == Tab::Checks {
            if let Some((report, standalone)) = &self.check {
                Task::Check {
                    manifest: standalone.then(|| report.manifest.clone()),
                    requested: if *standalone {
                        self.shell.check_profiles.clone()
                    } else {
                        self.requested_profiles.clone()
                    },
                }
            } else {
                Task::Refresh
            }
        } else {
            Task::Refresh
        }
    }
    fn adopt_candidate(&mut self) {
        if !super::discovery_tree::contains(self, self.candidate_selected) {
            return;
        }
        if let Some(candidate) = self
            .discovery
            .as_ref()
            .and_then(|d| d.report.candidates.get(self.candidate_selected))
        {
            if !candidate.supported_for_adoption {
                self.status = "Not eligible for adoption. Only owned regular files with one link can be added.".into();
                return;
            }
            let home = &self.discovery.as_ref().expect("selected discovery").home;
            self.shell.adoption.suggest(&candidate.entry.path, home);
            self.shell.scroll = 0;
            self.shell.overlay = Some(Overlay::Form(Form::Adopt));
        }
    }
    #[cfg(test)]
    pub fn page_actions(&self) -> Vec<Action> {
        super::context::page_actions(self)
    }
    fn row_count(&self) -> usize {
        self.data.as_ref().map_or(0, |data| match self.tab {
            Tab::Files => data.files.len(),
            Tab::Recovery => data.history.len(),
            _ => 0,
        })
    }
    pub(super) fn file_review_needs_environment(&self) -> bool {
        self.tab == Tab::Files
            && self.registered_repository()
            && matches!(self.preview.as_ref().map(|p| &p.pending), Some(Pending::Files(plan))
                if plan.has_blockers() && plan.inputs.files.iter().any(|file| !file.mapping.requires.is_empty()))
    }
    pub fn batch_removal_ids(&self) -> Vec<String> {
        match self.preview.as_ref().map(|p| &p.pending) {
            Some(Pending::Batch(plan))
                if plan.inputs.action == dort_core::batch::Action::Remove =>
            {
                plan.inputs
                    .items
                    .iter()
                    .flat_map(|s| s.files.iter().map(|f| f.mapping.id.clone()))
                    .collect()
            }
            _ => vec![],
        }
    }
    pub(super) fn preview_approval(&self) -> Approval {
        let blocked = self.preview.as_ref().is_none_or(|p| p.pending.blocked());
        if self.preview.as_ref().is_some_and(|p| {
            matches!(
                p.pending,
                super::actions::Pending::Conversion(_)
                    | super::actions::Pending::ConversionRecovery(_)
            )
        }) {
            return Approval::ungated(self.dry_run, blocked);
        }
        Approval::review(&self.hits, ReviewStage::Changes, self.dry_run, blocked)
    }
}
