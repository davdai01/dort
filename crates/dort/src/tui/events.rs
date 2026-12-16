//! Input/render loop with one owned worker. Quit joins it.
use super::actions::{self, Output, Task};
use super::task_surfaces::LogEntry;
use dort_core::{adoption::StepProgress, context::HostContext};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    thread::{self, JoinHandle},
};

pub struct Worker {
    handle: Option<JoinHandle<dort_core::Result<Output>>>,
    events: Receiver<LogEntry>,
}
impl Worker {
    pub fn start(
        task: Task,
        host: HostContext,
        repository: Option<PathBuf>,
    ) -> std::io::Result<Self> {
        let (sender, events) = mpsc::channel();
        let handle = thread::Builder::new()
            .name("dort-tui-service".into())
            .spawn(move || {
                actions::perform_scoped_with_install_progress(
                    task,
                    &host,
                    repository,
                    &[],
                    actions::ProgressObservers {
                        event: |event: &dort_core::adoption::Event| {
                            let _ = sender.send(LogEntry::from_event(event));
                            Ok(())
                        },
                        install: |tool: &str, event: dort_core::tools::install::Event| {
                            let _ = sender.send(LogEntry::from_install(tool, event));
                        },
                        step: |event: &dort_core::environment::StepEvent| {
                            let _ = sender.send(LogEntry::from_step(event));
                            Ok(())
                        },
                        work: |label: &str, progress: Option<(usize, usize)>| {
                            let _ = sender.send(LogEntry::from_work(
                                label,
                                progress.map(|(position, total)| StepProgress { position, total }),
                            ));
                        },
                    },
                )
            })?;
        Ok(Self {
            handle: Some(handle),
            events,
        })
    }
    pub fn drain(&self) -> Vec<LogEntry> {
        self.events.try_iter().collect()
    }
    pub fn finished(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| h.is_finished())
    }
    pub fn join(&mut self) -> std::thread::Result<dort_core::Result<Output>> {
        self.handle.take().expect("worker joined once").join()
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::app::{App, Tab};
    use crate::tui::task_surfaces::{EventKey, LogEntry};
    use dort_core::adoption::StepProgress;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    #[test]
    fn active_worker_keeps_input_responsive_and_is_joined_on_error_cleanup() {
        let (release, wait) = mpsc::channel();
        let (done, completed) = mpsc::channel();
        let (progress_sender, events) = mpsc::channel();
        let worker = Worker {
            handle: Some(thread::spawn(move || {
                progress_sender
                    .send(LogEntry::from_install(
                        "test-tool",
                        dort_core::tools::install::Event::FreshValidation,
                    ))
                    .unwrap();
                wait.recv().unwrap();
                done.send(()).unwrap();
                Ok(Output::Completed(actions::Completion {
                    update: crate::tui::actions::Update::Reload,
                    operation: "test",
                    transaction_id: None,
                    repository: None,
                }))
            })),
            events,
        };
        let mut app = App::new(false);
        app.start(true);
        app.key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE), 80, 24);
        let navigation_paused = app.tab == Tab::Overview && app.interaction_notice.is_some();
        app.key(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            80,
            24,
        );
        let joined_exit_requested = app.exit_requested() && !app.should_quit();
        let was_waiting = !worker.finished();
        // Simulate rendering/input failure: dropping the owned worker must join it.
        let cleanup = thread::spawn(move || drop(worker));
        let cleanup_waited = completed.try_recv().is_err();
        // Release and join before asserting, so a failed input assertion cannot
        // deadlock the test while Worker::drop correctly waits for this channel.
        release.send(()).unwrap();
        cleanup.join().unwrap();
        completed.recv().unwrap();
        assert!(navigation_paused);
        assert!(joined_exit_requested && was_waiting && cleanup_waited);
    }
    #[test]
    fn worker_drains_all_queued_events_in_order() {
        let (sender, events) = mpsc::channel();
        let worker = Worker {
            handle: None,
            events,
        };
        let entries = (1..=3)
            .map(|position| LogEntry {
                key: EventKey::EnvironmentStep(position),
                label: format!("Step {position}"),
                progress: Some(StepProgress { position, total: 3 }),
            })
            .collect::<Vec<_>>();
        for entry in &entries {
            sender.send(entry.clone()).unwrap();
        }
        assert_eq!(worker.drain(), entries);
        assert!(worker.drain().is_empty());
    }
}
