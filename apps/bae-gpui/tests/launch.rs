#![cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]

use std::{env, fs, path::PathBuf, process::Command, rc::Rc};

use bae_gpui::{
    diagnostics,
    instance::{launch_in_test_home, Edition, Launch},
    open_window_with_host, ApplicationServices, BuildStamp, FirstRequest, RootView,
};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    fonts::load_bundled_fonts,
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
    BridgeDiagnosticsConfig,
};
use bae_gpui_bae_kit_views::shot_elements::{Paint, PaintedElement, Role, ShotPaint};
use bae_gpui_fixtures::RealLibraryFixture;
use bae_gpui_services::this_computer::ThisComputer;
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;
use gpui::{
    App, Application, GraphicalEnvironment, Pixels, Point, QuitMode, WindowAppearance,
    WindowingRequest,
};

#[test]
fn launches_opens_its_library_takes_the_oss_input_and_quits() {
    let runner =
        PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests/launch_display.sh");
    let status = Command::new("bash")
        .arg(runner)
        .arg(env::current_exe().unwrap())
        .status()
        .unwrap_or_else(|error| panic!("Start the native launch test: {error}"));
    assert!(status.success(), "The native launch test exited with {status}");
}

#[test]
#[ignore = "the launch runner starts this case inside a private native display"]
fn native_app_child() {
    let private_home = PathBuf::from(env::var_os("BAE_SMOKE_HOME").unwrap());
    let ready_pipe = PathBuf::from(env::var_os("BAE_SMOKE_READY").unwrap());
    let edition = Edition::Bae;
    let Launch::Primary(primary) = launch_in_test_home(&private_home, edition).unwrap() else {
        panic!("The private home already has a player");
    };
    let primary = Rc::new(primary);
    let fixture = gpui::block_on(RealLibraryFixture::empty()).unwrap();
    let host = fixture.host.clone();
    let platform = gpui_platform::current_platform(false);
    load_bundled_fonts(platform.text_system().as_ref()).unwrap();
    let display = GraphicalEnvironment::detect();
    let backend = env::var("BAE_SMOKE_BACKEND").unwrap();
    assert_eq!(display.guess_compositor().to_ascii_lowercase(), backend);
    let wayland = backend == "wayland";
    let (_diagnostics, bridge, reporter) =
        diagnostics::start(Ok(None), Ok(BridgeDiagnosticsConfig::Disabled));
    let sorts = BrowseSortPreferences::new(&private_home);
    let restore = GpuiRestorePreference::open(&private_home);
    let appearance = GpuiAppearancePreferences::open(&private_home);
    let build = BuildStamp { version: "0.0-dev", revision: None };
    let services = ApplicationServices::new(
        Ok(private_home),
        bridge,
        sorts.clone(),
        restore.clone(),
        build,
        None,
    );
    let application = Application::with_platform(platform)
        .with_windowing(WindowingRequest::Windowed(display))
        .with_quit_mode(QuitMode::LastWindowClosed);
    let updates = |_: &mut gpui::App| None;
    let status = bae_gpui::run(
        application,
        primary,
        edition,
        services,
        reporter,
        updates,
        move |cx, _, _, _, _| {
            cx.set_global(appearance);
            let mut steps = Steps::new(ready_pipe.clone());
            cx.set_global(ShotPaint::new(move |paint| {
                if let Paint::Element(element) = paint {
                    steps.observe(element);
                }
                None
            }));
            // The test reads painted frames and their layout, so nothing on them animates.
            cx.set_reduce_motion(true);
            let opening = open_window_with_host(
                cx,
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                || Ok(LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }),
                MessageBugs::new(|detail| panic!("{detail}")),
                host,
                sorts,
                restore,
                Rc::new(|_| {}),
                ThisComputer {
                    name: "Test computer".into(),
                    scanner_camera: std::rc::Rc::new(|| panic!("the launch test scans no code")),
                    now: std::rc::Rc::new(std::time::SystemTime::now),
                    time_zone: std::rc::Rc::new(bae_gpui_bae_kit_services::read_device_zone),
                    network_names: std::rc::Rc::new(|_, _| gpui::Task::ready(Default::default())),
                    open_windows_security: std::rc::Rc::new(|_, _| {
                        panic!("this test opens no Windows Security")
                    }),
                    open_folder: std::rc::Rc::new(|_, _, _| panic!("the launch opens no folder")),
                    pick_path: std::rc::Rc::new(|_, _| panic!("the launch opens no file picker")),
                },
                build,
                FirstRequest::Discover,
                None,
                Default::default(),
            );

            if wayland {
                report_keyboard_focus(ready_pipe.clone(), cx);
            }
            opening
        },
    );
    assert_eq!(status, 0, "{}", fixture.log());
}

/// What the runner waits for next, as the window paints it.
enum Step {
    /// The empty library, over which the runner presses *Import*.
    Library {
        import_tab: Option<Point<Pixels>>,
    },
    /// The empty Import section, where the runner types in the search field.
    Import,
    /// The search field with the typed text, after which the runner quits.
    Search,
    Done,
}

/// Tells the runner through its FIFO that each step shows.
struct Steps {
    pipe: PathBuf,
    step: Step,
}

impl Steps {
    fn new(pipe: PathBuf) -> Self {
        Self { pipe, step: Step::Library { import_tab: None } }
    }

    fn observe(&mut self, element: PaintedElement) {
        let PaintedElement { semantics, bounds, .. } = element;
        let label = semantics.label.as_deref();
        match &mut self.step {
            Step::Library { import_tab } => {
                if semantics.role == Role::Tab && label == Some("Import") {
                    *import_tab = Some(bounds.center());
                }
                if label == Some("No albums") {
                    let tab = import_tab.expect("the title bar paints its tabs before the grid");
                    report(
                        &self.pipe,
                        &format!("library {:.0} {:.0}", f32::from(tab.x), f32::from(tab.y)),
                    );
                    self.step = Step::Import;
                }
            }
            Step::Import => {
                if label == Some("Add a folder to import music from") {
                    report(&self.pipe, "import");
                    self.step = Step::Search;
                }
            }
            Step::Search => {
                if semantics.role == Role::Field
                    && label == Some("Search")
                    && semantics.focused == Some(true)
                    && semantics.value.as_deref() == Some("Album")
                {
                    report(&self.pipe, "search");
                    self.step = Step::Done;
                }
            }
            Step::Done => {}
        }
    }
}

#[expect(clippy::disallowed_methods, reason = "Signal the launch runner through its private FIFO")]
fn report(pipe: &std::path::Path, line: &str) {
    fs::write(pipe, format!("{line}\n")).unwrap();
}

/// Tells the runner once the window has the keyboard, which a Wayland compositor gives after it
/// focuses the window.
fn report_keyboard_focus(pipe: PathBuf, cx: &mut App) {
    cx.observe_new::<RootView>(move |_, window, cx| {
        let window = window.expect("the root view is a window's");
        let mut pending = Some(pipe.clone());
        cx.observe_window_activation(window, move |_, window, _| {
            if window.is_window_active() {
                if let Some(pipe) = pending.take() {
                    report(&pipe, "focused");
                }
            }
        })
        .detach();
    })
    .detach();
}
