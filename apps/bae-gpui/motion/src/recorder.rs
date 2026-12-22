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
use gpui::motion;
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
    files: Vec<Artifact>,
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

fn run_scene(
    scene: Scene,
    rate: RefreshRate,
) -> Result<(Trace, motion::Capture, Vec<DriverEvent>)> {
    if !motion::begin(RECORDS) {
        return Err("A frame capture already runs".into());
    }
    let (events, inbox) = mpsc::sync_channel::<DriverEvent>(256);
    let writer = thread::spawn(move || -> std::result::Result<Vec<DriverEvent>, String> {
        let mut output = io::stdout().lock();
        let mut events = Vec::new();
        for event in inbox {
            output_line(&mut output, &event).map_err(|error| error.to_string())?;
            events.push(event);
        }
        Ok(events)
    });

    let run = Rc::new(RefCell::new(None));
    let run_in_app = Rc::clone(&run);
    gpui_platform::application().run(move |cx| {
        cx.set_app_identity("fm.bae.motion", "bae motion recorder");
        cx.spawn(async move |cx| {
            let result = SceneRun::open(scene, rate, events, cx).await;
            let failed = result.is_err();
            *run_in_app.borrow_mut() = Some(result);
            if failed {
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });

    let capture = motion::finish().ok_or("The frame capture closed before the scene ended")?;
    let result = run.borrow_mut().take().ok_or("GPUI did not start the scene")?;
    let trace = match result {
        Ok(run) => capture::trace(scene, run.borrow_mut().take_result(), &capture),
        Err(error) => Trace {
            version: VERSION,
            scene: scene.name().to_owned(),
            completed: false,
            issues: vec![format!("GPUI could not open the window: {error}")],
            lost_records: capture.lost,
            modes: Vec::new(),
            actions: Vec::new(),
            draws: Vec::new(),
            attempts: Vec::new(),
        },
    };
    let driver = writer.join().map_err(|_| "The driver event writer panicked")??;
    Ok((trace, capture, driver))
}

fn artifact(output: &Path, name: String) -> Result<Artifact> {
    let mut file = File::open(output.join(&name))?;
    let mut digest = Sha256::new();
    let bytes = io::copy(&mut file, &mut digest)?;
    Ok(Artifact { path: name, bytes, sha256: format!("{:x}", digest.finalize()) })
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut file = BufWriter::new(File::create_new(path)?);
    output_line(&mut file, value)
}

fn capture_run(
    scene: Scene,
    rate: RefreshRate,
    output: &Path,
    run: &str,
    commit: &str,
) -> Result<Verdict> {
    let (trace, capture, driver) = run_scene(scene, rate)?;
    let summary = score(&trace);
    let trace_name = "trace.json.gz";
    let mut gzip =
        GzEncoder::new(File::create_new(output.join(trace_name))?, Compression::default());
    serde_json::to_writer(
        &mut gzip,
        &CaptureFile { trace: &trace, frames: &capture.records, driver: &driver },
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
    write_json(
        &output.join("manifest.json"),
        &Manifest {
            version: VERSION,
            run,
            commit,
            entry_point: "record-motion",
            os: env::consts::OS,
            arch: env::consts::ARCH,
            configuration: "gpui_motion",
            gpui: "0.3.0",
            scenes: vec![scene.name()],
            status,
            files,
        },
    )?;
    Ok(status)
}

fn output_folder(path: &str) -> Result<PathBuf> {
    let path = Path::new(path).canonicalize()?;
    if path.ancestors().any(|parent| parent.join(".git").exists()) {
        return Err("Choose an output folder outside the checkout".into());
    }
    if fs::read_dir(&path)?.next().transpose()?.is_some() {
        return Err("Choose an empty output folder".into());
    }
    Ok(path)
}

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
            if let [scene] = scenes.as_slice() {
                capture_run(*scene, rate, &output, run, commit)
            } else {
                capture_batch(&args, &scenes, &output, run, commit)
            }
        }
        _ => Err(
            "Run record-motion record SCENES HZ OUTPUT RUN COMMIT or record-motion replay TRACE"
                .into(),
        ),
    }
}

fn capture_batch(
    args: &[String],
    scenes: &[Scene],
    output: &Path,
    run: &str,
    commit: &str,
) -> Result<Verdict> {
    let mut status = Verdict::Pass;
    let mut summaries = Vec::new();
    let mut files = Vec::new();
    let executable = env::current_exe()?;
    for scene in scenes {
        let folder = output.join(scene.name());
        fs::create_dir(&folder)?;
        let child = std::process::Command::new(&executable)
            .args(["record", scene.name(), &args[2]])
            .arg(&folder)
            .args([run, commit])
            .status()?;
        let verdict = match child.code() {
            Some(0) => Verdict::Pass,
            Some(1) if folder.join("manifest.json").exists() => Verdict::Fail,
            _ => Verdict::Incomplete,
        };
        status = match (status, verdict) {
            (Verdict::Incomplete, _) | (_, Verdict::Incomplete) => Verdict::Incomplete,
            (Verdict::Fail, _) | (_, Verdict::Fail) => Verdict::Fail,
            _ => Verdict::Pass,
        };
        summaries.push((scene.name(), verdict));
        for name in ["summary.json", "trace.json.gz", "manifest.json"] {
            let relative = format!("{}/{name}", scene.name());
            if output.join(&relative).exists() {
                files.push(artifact(output, relative)?);
            }
        }
    }
    write_json(
        &output.join("summary.json"),
        &serde_json::json!({ "version": VERSION, "verdict": status, "scenes": summaries }),
    )?;
    files.push(artifact(output, "summary.json".to_owned())?);
    write_json(
        &output.join("manifest.json"),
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
    )?;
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
