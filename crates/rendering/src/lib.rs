//! # wordpop-rendering
//!
//! Turns a project into MP4 files. The pipeline has explicit stages:
//!
//! 1. **Preflight** – validate the document and resolve every asset.
//! 2. **Audio plan + mix** – resolve sound placements to absolute times and
//!    mix them into one WAV with FFmpeg.
//! 3. **Frames** – render frames in parallel worker threads (one renderer
//!    each) and stream them, in order, into the FFmpeg encoder.
//! 4. **Finalize + verify** – move the file into place and check it with FFprobe.
//!
//! See `docs/RENDERING.md` for details.

pub mod audio_plan;
pub mod export;
pub mod naming;
pub mod preflight;
pub mod queue;

pub use export::{ExportContext, ExportOutcome, ExportProgress, ExportStage, RendererFactory, run_export};
pub use preflight::{PreflightReport, preflight};
pub use queue::{ExportJob, JobState, RenderQueue};

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("the project cannot be exported:\n{0}")]
    Preflight(String),
    #[error(transparent)]
    Media(#[from] wordpop_media::MediaError),
    #[error(transparent)]
    Graphics(#[from] wordpop_graphics::GraphicsError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("export cancelled")]
    Cancelled,
    #[error("output verification failed: {0}")]
    Verification(String),
    #[error("render worker failed: {0}")]
    Worker(String),
}

pub type Result<T> = std::result::Result<T, RenderError>;
