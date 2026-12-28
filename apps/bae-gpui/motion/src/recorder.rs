use std::{
    cell::RefCell,
    env,
    error::Error,
    fs::{self, File},
    io::{self, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    rc::Rc,
    sync::mpsc,
    thread,
};

use bae_gpui_motion::{
    capture,
    scene::{DriverEvent, Scene, SceneRun},
    score::{score, Verdict},
    trace::{RefreshRate, Trace, VERSION},
};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use gpui::{motion, AnyWindowHandle, AsyncApp};
use serde::Serialize;
use sha2::{Digest, Sha256};

const RECORDS: usize = 65_536;
const MAX_RESULT_BYTES: u64 = 32 * 1024 * 1024;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Serialize)]
struct Manifest<'a> {
    version: u32,
    run: &'a str,
    commit: &'a str,
    entry_point: &'static str,
    os: &'static str,
    arch: &'static str,
    configuration: &'static str,
    gpui: &'static str,
    scenes: Vec<&'static str>,
    status: Verdict,
    files: &'a [Artifact],
}

#[derive(Serialize)]
struct Artifact {
    path: String,
    bytes: u64,
    sha256: String,
}

#[derive(Serialize)]
struct CaptureFile<'a> {
    trace: &'a Trace,
    frames: &'a [motion::Record],
    driver: &'a [DriverEvent],
}

fn output_line<T: Serialize>(output: &mut impl Write, event: &T) -> Result<()> {
    serde_json::to_writer(&mut *output, event)?;
    output.write_all(b"\n")?;
    output.flush()?;
    Ok(())
}

/// What one scene's run leaves to write.
struct Recorded {
    trace: Trace,
    frames: motion::Recording,
    driver: Vec<DriverEvent>,
}

/// Runs `scene` in the running app. `window` is the previous scene's window, and
/// this leaves this scene's there.
async fn record_scene(
    scene: Scene,
    rate: RefreshRate,
    window: &mut Option<AnyWindowHandle>,
    cx: &mut AsyncApp,
) -> Result<Recorded> {
    let capture = motion::Capture::new(RECORDS);
    cx.update(|cx| cx.set_motion_capture(capture.clone()));
    let (events, inbox) = mpsc::sync_channel::<DriverEvent>(256);
    #[expect(
        clippy::disallowed_methods,
        reason = "this function joins the thread after the scene and takes over its panic"
    )]
    let writer = thread::spawn(move || -> std::result::Result<Vec<DriverEvent>, String> {
        let mut output = io::stdout().lock();
        let mut events = Vec::new();
        for event in inbox {
            output_line(&mut output, &event).map_err(|error| error.to_string())?;
            events.push(event);
        }
        Ok(events)
    });
    let result = SceneRun::record(scene, rate, events, *window, cx).await;
    let frames = capture.finish();
    let trace = match result {
        Ok((opened, run)) => {
            *window = Some(opened);
            capture::trace(scene, run, &frames)
        }
        Err(error) => Trace {
            version: VERSION,
            scene: scene.name().to_owned(),
            completed: false,
            issues: vec![format!("GPUI could not open the window: {error}")],
            lost_records: frames.lost,
            modes: Vec::new(),
            actions: Vec::new(),
            draws: Vec::new(),
            attempts: Vec::new(),
        },
    };
    let driver = match writer.join() {
        Ok(events) => events?,
        Err(panic) => std::panic::resume_unwind(panic),
    };
    Ok(Recorded { trace, frames, driver })
}

#[expect(
    clippy::disallowed_methods,
    reason = "the recorder's result files are its caller's, and coven has none of them"
)]
fn artifact(output: &Path, name: String) -> Result<Artifact> {
    let mut file = File::open(output.join(&name))?;
    let mut digest = Sha256::new();
    let bytes = io::copy(&mut file, &mut digest)?;
    Ok(Artifact { path: name, bytes, sha256: format!("{:x}", digest.finalize()) })
}

#[expect(
    clippy::disallowed_methods,
    reason = "the recorder's result files are its caller's, and coven has none of them"
)]
fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut file = BufWriter::new(File::create_new(path)?);
    output_line(&mut file, value)
}

/// Writes the manifest of the files that a run left in `folder`.
fn write_manifest(
    folder: &Path,
    run: &str,
    commit: &str,
    scenes: &[Scene],
    status: Verdict,
    files: &[Artifact],
) -> Result<()> {
    write_json(
        &folder.join("manifest.json"),
        &Manifest {
            version: VERSION,
            run,
            commit,
            entry_point: "record-motion",
            os: env::consts::OS,
            arch: env::consts::ARCH,
            configuration: "gpui_motion",
            gpui: "0.3.0",
            scenes: scenes.iter().map(|scene| scene.name()).collect(),
            status,
            files,
        },
    )
}

/// Writes a scene's trace, summary and manifest into `output`, and returns the
/// scene's verdict with the files that the manifest lists.
#[expect(
    clippy::disallowed_methods,
    reason = "the recorder's result files are its caller's, and coven has none of them"
)]
fn write_scene(
    scene: Scene,
    recorded: Recorded,
    output: &Path,
    run: &str,
    commit: &str,
) -> Result<(Verdict, Vec<Artifact>)> {
    let Recorded { trace, frames, driver } = recorded;
    let summary = score(&trace);
    let trace_name = "trace.json.gz";
    let mut gzip =
        GzEncoder::new(File::create_new(output.join(trace_name))?, Compression::default());
    serde_json::to_writer(
        &mut gzip,
        &CaptureFile { trace: &trace, frames: &frames.records, driver: &driver },
    )?;
    gzip.finish()?.sync_all()?;
    let trace_file = artifact(output, trace_name.to_owned())?;
    let (status, files) = if trace_file.bytes > MAX_RESULT_BYTES {
        fs::remove_file(output.join(trace_name))?;
        let status = Verdict::Incomplete;
        write_json(
            &output.join("summary.json"),
            &serde_json::json!({
                "version": VERSION,
                "verdict": status,
                "bytes": trace_file.bytes,
                "missing": ["The compressed trace exceeded the result size limit"],
            }),
        )?;
        (status, vec![artifact(output, "summary.json".to_owned())?])
    } else {
        write_json(&output.join("summary.json"), &summary)?;
        (summary.verdict, vec![artifact(output, "summary.json".to_owned())?, trace_file])
    };
    write_manifest(output, run, commit, &[scene], status, &files)?;
    Ok((status, files))
}

#[expect(
    clippy::disallowed_methods,
    reason = "the output folder is its caller's, and coven has no file in it"
)]
fn output_folder(path: &str) -> Result<PathBuf> {
    let path = Path::new(path).canonicalize()?;
    for parent in path.ancestors() {
        if parent.join(".git").try_exists()? {
            return Err("Choose an output folder outside the checkout".into());
        }
    }
    if fs::read_dir(&path)?.next().transpose()?.is_some() {
        return Err("Choose an empty output folder".into());
    }
    Ok(path)
}

#[expect(
    clippy::disallowed_methods,
    reason = "the trace is a file that the caller names, not one of coven's"
)]
fn replay(path: &str) -> Result<Verdict> {
    #[derive(serde::Deserialize)]
    struct RecordedTrace {
        trace: Trace,
    }
    let file: RecordedTrace =
        serde_json::from_reader(GzDecoder::new(BufReader::new(File::open(path)?)))?;
    let summary = score(&file.trace);
    output_line(&mut io::stdout().lock(), &summary)?;
    Ok(summary.verdict)
}

fn run() -> Result<Verdict> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, path] if command == "replay" => replay(path),
        [command, scenes, hz, output, run, commit] if command == "record" => {
            let rate = match hz.as_str() {
                "60" => RefreshRate::Hz60,
                "120" => RefreshRate::Hz120,
                "60000/1001" => RefreshRate::Hz60Div1001,
                "120000/1001" => RefreshRate::Hz120Div1001,
                _ => return Err("Choose 60, 120, 60000/1001 or 120000/1001 Hz".into()),
            };
            let output = output_folder(output)?;
            let scenes = scenes
                .split(',')
                .map(|name| Scene::named(name).ok_or_else(|| format!("Unknown scene {name}")))
                .collect::<std::result::Result<Vec<_>, _>>()?;
            record(scenes, rate, output, run.clone(), commit.clone())
        }
        _ => Err(
            "Run record-motion record SCENES HZ OUTPUT RUN COMMIT or record-motion replay TRACE"
                .into(),
        ),
    }
}

/// Records `scenes` in turn in one launch of the app.
fn record(
    scenes: Vec<Scene>,
    rate: RefreshRate,
    output: PathBuf,
    run: String,
    commit: String,
) -> Result<Verdict> {
    let recorded = Rc::new(RefCell::new(None));
    let recorded_in_app = Rc::clone(&recorded);
    gpui_platform::application().run(move |cx| {
        cx.set_app_identity("fm.bae.motion", "bae motion recorder");
        cx.spawn(async move |cx| {
            let verdict = record_scenes(&scenes, rate, &output, &run, &commit, cx).await;
            *recorded_in_app.borrow_mut() = Some(verdict);
            cx.update(|cx| cx.quit());
        })
        .detach();
        cx.activate(true);
    });
    let verdict = recorded.borrow_mut().take();
    verdict.ok_or("GPUI quit before the recorder wrote every scene")?
}

/// One scene's files go into `output` itself. Several scenes get a folder each,
/// with a summary and a manifest of them all beside the folders.
#[expect(
    clippy::disallowed_methods,
    reason = "the recorder's result files are its caller's, and coven has none of them"
)]
async fn record_scenes(
    scenes: &[Scene],
    rate: RefreshRate,
    output: &Path,
    run: &str,
    commit: &str,
    cx: &mut AsyncApp,
) -> Result<Verdict> {
    let mut window = None;
    if let [scene] = scenes {
        let recorded = record_scene(*scene, rate, &mut window, cx).await?;
        let (verdict, _) = write_scene(*scene, recorded, output, run, commit)?;
        return Ok(verdict);
    }
    let mut status = Verdict::Pass;
    let mut summaries = Vec::new();
    let mut files = Vec::new();
    for &scene in scenes {
        let folder = output.join(scene.name());
        fs::create_dir(&folder)?;
        let recorded = record_scene(scene, rate, &mut window, cx).await?;
        let (verdict, scene_files) = write_scene(scene, recorded, &folder, run, commit)?;
        status = match (status, verdict) {
            (Verdict::Incomplete, _) | (_, Verdict::Incomplete) => Verdict::Incomplete,
            (Verdict::Fail, _) | (_, Verdict::Fail) => Verdict::Fail,
            _ => Verdict::Pass,
        };
        summaries.push((scene.name(), verdict));
        files.extend(
            scene_files
                .into_iter()
                .map(|file| Artifact { path: format!("{}/{}", scene.name(), file.path), ..file }),
        );
        files.push(artifact(output, format!("{}/manifest.json", scene.name()))?);
    }
    write_json(
        &output.join("summary.json"),
        &serde_json::json!({ "version": VERSION, "verdict": status, "scenes": summaries }),
    )?;
    files.push(artifact(output, "summary.json".to_owned())?);
    write_manifest(output, run, commit, scenes, status, &files)?;
    Ok(status)
}

pub(crate) fn main() -> ExitCode {
    match run() {
        Ok(verdict) => verdict.exit_code(),
        Err(error) => {
            if let Err(write_error) = writeln!(io::stderr().lock(), "{error}") {
                return if write_error.kind() == io::ErrorKind::BrokenPipe {
                    ExitCode::from(2)
                } else {
                    ExitCode::FAILURE
                };
            }
            ExitCode::FAILURE
        }
    }
}
