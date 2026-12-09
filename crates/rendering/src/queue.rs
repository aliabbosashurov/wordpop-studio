//! Sequential export queue running on a background thread.
//!
//! Each job carries an immutable snapshot of the project, so editing while
//! exporting never affects a running render. A failing job is marked failed
//! and the queue moves on; failed or cancelled jobs can be retried.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wordpop_core::Project;

use crate::export::{ExportContext, ExportOutcome, ExportProgress, run_export};
use crate::RenderError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum JobState {
    Queued,
    Running { progress: ExportProgress },
    Done { outcome: ExportOutcome },
    Failed { error: String },
    Cancelled,
}

impl JobState {
    const fn is_finished(&self) -> bool {
        matches!(self, Self::Done { .. } | Self::Failed { .. } | Self::Cancelled)
    }
}

/// Public view of a job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ExportJob {
    pub id: String,
    pub project_name: String,
    /// e.g. "Part 2 of 5" or "Full video".
    pub label: String,
    pub output_path: String,
    pub scene_count: u32,
    pub state: JobState,
    pub created_at: String,
}

struct Entry {
    info: ExportJob,
    project: Arc<Project>,
    project_dir: PathBuf,
    scenes: Vec<usize>,
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
struct State {
    jobs: Vec<Entry>,
    shutdown: bool,
}

/// Builds the export context for a job's project bundle.
pub type ContextProvider = Arc<dyn Fn(&Path, &str) -> Result<ExportContext, String> + Send + Sync>;
/// Receives every job update.
pub type JobListener = Arc<dyn Fn(&ExportJob) + Send + Sync>;

#[derive(Clone)]
pub struct RenderQueue {
    shared: Arc<(Mutex<State>, Condvar)>,
}

impl RenderQueue {
    /// Starts the queue worker thread.
    #[must_use]
    pub fn start(provider: ContextProvider, listener: JobListener) -> Self {
        let queue = Self { shared: Arc::new((Mutex::new(State::default()), Condvar::new())) };
        let worker = queue.clone();
        std::thread::Builder::new()
            .name("export-queue".into())
            .spawn(move || worker.run(&provider, &listener))
            .expect("spawn export queue thread");
        queue
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.shared.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn update(&self, id: &str, state: JobState, listener: &JobListener) {
        let info = {
            let mut st = self.lock();
            let Some(entry) = st.jobs.iter_mut().find(|j| j.info.id == id) else { return };
            entry.info.state = state;
            entry.info.clone()
        };
        listener(&info);
    }

    fn run(&self, provider: &ContextProvider, listener: &JobListener) {
        loop {
            let next = {
                let mut st = self.lock();
                loop {
                    if st.shutdown {
                        return;
                    }
                    if let Some(e) = st.jobs.iter().find(|j| j.info.state == JobState::Queued) {
                        break (e.info.id.clone(), Arc::clone(&e.project), e.project_dir.clone(), e.scenes.clone(), Arc::clone(&e.cancel), PathBuf::from(&e.info.output_path));
                    }
                    st = self.shared.1.wait(st).unwrap_or_else(std::sync::PoisonError::into_inner);
                }
            };
            let (id, project, dir, scenes, cancel, output) = next;
            let initial = ExportProgress { stage: crate::ExportStage::Preflight, frames_done: 0, frames_total: 0, render_fps: 0.0, eta_seconds: None };
            self.update(&id, JobState::Running { progress: initial }, listener);
            let result = provider(&dir, &id).map_err(RenderError::Worker).and_then(|ctx| {
                let mut report = |p: ExportProgress| self.update(&id, JobState::Running { progress: p }, listener);
                run_export(&ctx, &project, &scenes, &output, &cancel, &mut report)
            });
            let state = match result {
                Ok(outcome) => {
                    tracing::info!(job = %id, path = %outcome.output_path, "export finished");
                    JobState::Done { outcome }
                }
                Err(RenderError::Cancelled) => JobState::Cancelled,
                Err(err) => {
                    tracing::error!(job = %id, %err, "export failed");
                    JobState::Failed { error: err.to_string() }
                }
            };
            self.update(&id, state, listener);
        }
    }

    /// Adds a job and returns its id.
    pub fn enqueue(&self, project: Arc<Project>, project_dir: PathBuf, scenes: Vec<usize>, output: PathBuf, label: String) -> ExportJob {
        let info = ExportJob {
            id: wordpop_core::new_id(),
            project_name: project.name.clone(),
            label,
            output_path: output.to_string_lossy().into_owned(),
            scene_count: u32::try_from(scenes.len()).unwrap_or(u32::MAX),
            state: JobState::Queued,
            created_at: wordpop_project::now_rfc3339(),
        };
        self.lock().jobs.push(Entry { info: info.clone(), project, project_dir, scenes, cancel: Arc::new(AtomicBool::new(false)) });
        self.shared.1.notify_all();
        info
    }

    /// Requests cancellation. Queued jobs are cancelled immediately.
    pub fn cancel(&self, id: &str) -> Option<ExportJob> {
        let mut st = self.lock();
        let entry = st.jobs.iter_mut().find(|j| j.info.id == id)?;
        entry.cancel.store(true, Ordering::Relaxed);
        if entry.info.state == JobState::Queued {
            entry.info.state = JobState::Cancelled;
        }
        Some(entry.info.clone())
    }

    /// Re-queues a failed or cancelled job.
    pub fn retry(&self, id: &str) -> Option<ExportJob> {
        let info = {
            let mut st = self.lock();
            let entry = st.jobs.iter_mut().find(|j| j.info.id == id && matches!(j.info.state, JobState::Failed { .. } | JobState::Cancelled))?;
            entry.cancel = Arc::new(AtomicBool::new(false));
            entry.info.state = JobState::Queued;
            entry.info.clone()
        };
        self.shared.1.notify_all();
        Some(info)
    }

    /// Removes finished jobs from the list.
    pub fn clear_finished(&self) {
        self.lock().jobs.retain(|j| !j.info.state.is_finished());
    }

    #[must_use]
    pub fn list(&self) -> Vec<ExportJob> {
        self.lock().jobs.iter().map(|j| j.info.clone()).collect()
    }

    /// Stops the worker after the current job; queued jobs are cancelled.
    pub fn shutdown(&self) {
        let mut st = self.lock();
        st.shutdown = true;
        for j in &mut st.jobs {
            j.cancel.store(true, Ordering::Relaxed);
        }
        self.shared.1.notify_all();
    }
}
