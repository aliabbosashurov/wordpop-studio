//! End-to-end export tests (require FFmpeg; skipped when it is absent).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use wordpop_core::{AssetRoots, ElementKind, Project};
use wordpop_graphics::{FontLibrary, Renderer};
use wordpop_media::locate_tools;
use wordpop_project::builtin::templates;
use wordpop_project::instantiate::DataRow;
use wordpop_project::project_from_template;
use wordpop_rendering::export::run_export;
use wordpop_rendering::queue::{JobState, RenderQueue};
use wordpop_rendering::{ExportContext, RendererFactory};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn factory() -> RendererFactory {
    Arc::new(|| {
        let mut fonts = FontLibrary::empty();
        for dir in ["heading", "body", "decorative"] {
            for e in std::fs::read_dir(repo().join("assets/fonts").join(dir)).unwrap().flatten() {
                if e.path().extension().is_some_and(|x| x == "ttf") {
                    fonts.load_file(&e.path()).unwrap();
                }
            }
        }
        Renderer::new(fonts, Arc::new(AssetRoots::default()))
    })
}

fn context(project_dir: &Path, work: &Path) -> Option<ExportContext> {
    let tools = locate_tools(None).ok()?;
    let resolver = Arc::new(AssetRoots { builtin: Some(repo().join("assets")), library: None, project: Some(project_dir.to_path_buf()) });
    let base = factory();
    let r2 = Arc::clone(&resolver);
    Some(ExportContext {
        tools,
        resolver: resolver.clone(),
        renderer_factory: Arc::new(move || {
            let mut r = base();
            r.set_resolver(r2.clone());
            r
        }),
        work_dir: work.to_path_buf(),
        threads: 4,
        verify: true,
    })
}

fn photo(dir: &Path, name: &str, tint: [u8; 3]) {
    std::fs::create_dir_all(dir.join("media")).unwrap();
    image::RgbImage::from_fn(900, 700, |x, y| {
        let ring = (((x as i32 - 450).pow(2) + (y as i32 - 350).pow(2)) as f32).sqrt() < 220.0;
        if ring { image::Rgb(tint) } else { image::Rgb([235, 238, 242]) }
    })
    .save(dir.join("media").join(name))
    .unwrap();
}

fn vocab_project(dir: &Path) -> Project {
    photo(dir, "pencil.png", [240, 180, 40]);
    photo(dir, "whistle.png", [40, 140, 200]);
    let row = |w: &str, p: &str, d: &str, img: &str| -> DataRow {
        [("word", w), ("pronunciation", p), ("definition", d), ("image", img)].into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect()
    };
    let rows = vec![
        row("Pencil", "/ˈpensəl/", "A tool used for writing or drawing.", "media/pencil.png"),
        row("Whistle", "/ˈwɪsəl/", "A device used to make a high-pitched sound.", "media/whistle.png"),
    ];
    let mut p = project_from_template(&templates::clean_educational(), "E2E Vocabulary", &rows);
    // Keep the test fast: shorter scenes, same structure.
    for s in &mut p.scenes {
        s.duration_ms = s.duration_ms.min(2_000);
    }
    p
}

#[test]
fn exports_a_verified_vocabulary_video() {
    let bundle = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let Some(ctx) = context(bundle.path(), &work.path().join("job")) else {
        eprintln!("ffmpeg missing; skipping");
        return;
    };
    let project = vocab_project(bundle.path());
    let out_dir = repo().join("tests/output");
    std::fs::create_dir_all(&out_dir).unwrap();
    let output = out_dir.join("e2e-vocabulary.mp4");
    let _ = std::fs::remove_file(&output);
    let indices: Vec<usize> = (0..project.scenes.len()).collect();
    let mut stages = Vec::new();
    let outcome = run_export(&ctx, &project, &indices, &output, &AtomicBool::new(false), &mut |p| stages.push(p.stage)).unwrap();

    assert_eq!(outcome.frames, 270, "2 x (2s question + 1.5s answer) + 2s closing, at 30 fps");
    let report = outcome.verification.unwrap();
    assert!(report.passed, "{report:#?}");
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert!(stages.contains(&wordpop_rendering::ExportStage::Rendering));
    assert!(!work.path().join("job").exists(), "scratch files removed");

    // Grab the answer frame of the first word for visual inspection.
    let tools = locate_tools(None).unwrap();
    let still = out_dir.join("e2e-answer-frame.png");
    let status = std::process::Command::new(&tools.ffmpeg)
        .args(["-v", "error", "-y", "-ss", "2.6", "-i"])
        .arg(&output)
        .args(["-frames:v", "1"])
        .arg(&still)
        .status()
        .unwrap();
    assert!(status.success());
}

/// A template laid out for 16:9 exports as a real 1920×1080 video (the verifier checks the size).
#[test]
fn exports_a_horizontal_video() {
    let bundle = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let Some(ctx) = context(bundle.path(), &work.path().join("job")) else {
        eprintln!("ffmpeg missing; skipping");
        return;
    };
    photo(bundle.path(), "pencil.png", [240, 180, 40]);
    let row: DataRow = [("word", "Pencil"), ("pronunciation", "/ˈpensəl/"), ("image", "media/pencil.png")].into_iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
    let wide = wordpop_project::reflow::fit_to_canvas(&templates::clean_educational(), wordpop_core::Canvas::HORIZONTAL_HD);
    let mut project = project_from_template(&wide, "E2E Horizontal", &[row]);
    for s in &mut project.scenes {
        s.duration_ms = s.duration_ms.min(1_000);
    }
    assert_eq!((project.canvas.width, project.canvas.height), (1920, 1080));
    let output = work.path().join("wide.mp4");
    let indices: Vec<usize> = (0..project.scenes.len()).collect();
    let outcome = run_export(&ctx, &project, &indices, &output, &AtomicBool::new(false), &mut |_| {}).unwrap();
    let report = outcome.verification.unwrap();
    assert!(report.passed, "{report:#?}");
    let dims = report.checks.iter().find(|c| c.name == "Dimensions").unwrap();
    assert_eq!(dims.actual, "1920×1080");
}

#[test]
fn missing_assets_block_export_without_output() {
    let bundle = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let Some(ctx) = context(bundle.path(), &work.path().join("job")) else { return };
    let mut project = vocab_project(bundle.path());
    for el in project.scenes.iter_mut().flat_map(|s| &mut s.elements) {
        if let ElementKind::Image(img) = &mut el.content {
            img.source = Some(wordpop_core::AssetRef::project("media/gone.png"));
        }
    }
    let output = work.path().join("never.mp4");
    let err = run_export(&ctx, &project, &[0, 1], &output, &AtomicBool::new(false), &mut |_| {}).unwrap_err();
    assert!(err.to_string().contains("Missing file media/gone.png"), "{err}");
    assert!(!output.exists());
}

#[test]
fn queue_runs_cancels_and_retries_jobs() {
    let bundle = tempfile::tempdir().unwrap();
    let work = tempfile::tempdir().unwrap();
    if context(bundle.path(), work.path()).is_none() {
        return;
    }
    let mut project = vocab_project(bundle.path());
    project.scenes.truncate(2);
    let project = Arc::new(project);
    let work_root = work.path().to_path_buf();
    let provider: wordpop_rendering::queue::ContextProvider =
        Arc::new(move |dir: &Path, id: &str| context(dir, &work_root.join(id)).ok_or_else(|| "no ffmpeg".to_owned()));
    let events = Arc::new(Mutex::new(Vec::<JobState>::new()));
    let ev = Arc::clone(&events);
    let queue = RenderQueue::start(provider, Arc::new(move |job| ev.lock().unwrap().push(job.state.clone())));

    let out = work.path().join("a.mp4");
    let first = queue.enqueue(Arc::clone(&project), bundle.path().into(), vec![0, 1], out.clone(), "Full video".into());
    let second = queue.enqueue(Arc::clone(&project), bundle.path().into(), vec![0], work.path().join("b.mp4"), "Part".into());
    queue.cancel(&second.id);

    let wait_done = |id: &str| {
        for _ in 0..600 {
            let st = queue.list().into_iter().find(|j| j.id == id).unwrap().state;
            if matches!(st, JobState::Done { .. } | JobState::Failed { .. } | JobState::Cancelled) {
                return st;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("job {id} did not finish");
    };
    assert!(matches!(wait_done(&first.id), JobState::Done { .. }));
    assert!(out.is_file());
    assert_eq!(wait_done(&second.id), JobState::Cancelled);
    queue.retry(&second.id).unwrap();
    assert!(matches!(wait_done(&second.id), JobState::Done { .. }));
    assert!(events.lock().unwrap().iter().any(|s| matches!(s, JobState::Running { .. })));
    queue.shutdown();
}
