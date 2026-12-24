#![cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]

use std::{env, fs, path::PathBuf, process::Command, rc::Rc};

use bae_gpui::RootView;
use bae_gpui::{
    diagnostics,
    instance::{launch_in_test_home, Edition, Launch},
    open_window_with_host, ApplicationServices, BuildStamp, FirstRequest,
};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    fonts::load_bundled_fonts,
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, MessageBugs},
    theme::GpuiTheme,
    BridgeDiagnosticsConfig,
};
use bae_gpui_fixtures::RealLibraryFixture;
use bae_gpui_services::this_computer::ThisComputer;
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;
use gpui::{
    App, Application, Entity, GraphicalEnvironment, QuitMode, WindowAppearance, WindowHandle,
    WindowingRequest,
};

#[test]
fn launch_and_quit() {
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
                    network_names: std::rc::Rc::new(|_, _| gpui::Task::ready(Default::default())),
                    open_folder: std::rc::Rc::new(|_, _, _| panic!("the launch opens no folder")),
                },
                build,
                FirstRequest::Discover,
                None,
            );

            let ready_pipe = ready_pipe.clone();
            cx.spawn(async move |cx| {
                let window = opening.await?;
                let root = window.entity(cx)?;
                cx.update(|cx| {
                    if !watch_library(&root, window, &ready_pipe, wayland, cx) {
                        let mut ready = Some(ready_pipe);
                        cx.observe(&root, move |root, cx| {
                            if let Some(pipe) = ready.as_ref() {
                                if watch_library(&root, window, pipe, wayland, cx) {
                                    ready = None;
                                }
                            }
                        })
                        .detach();
                    }
                });
                Ok(window)
            })
        },
    );
    assert_eq!(status, 0, "{}", fixture.log_tail());
}

/// Signals the runner once the open library's first reads have settled and the window has
/// drawn them. Whether the library has opened.
fn watch_library(
    root: &Entity<RootView>,
    window: WindowHandle<RootView>,
    ready: &std::path::Path,
    wayland: bool,
    cx: &mut App,
) -> bool {
    let Some(settled) = root.read(cx).smoke_library_settled().unwrap() else { return false };
    let ready = ready.to_path_buf();
    cx.spawn(async move |cx| {
        settled.await;
        cx.update(|cx| signal_after_draw(window, ready, wayland, cx));
    })
    .detach();
    true
}

#[expect(clippy::disallowed_methods, reason = "Signal the launch runner through its private FIFO")]
fn signal_after_draw(window: WindowHandle<RootView>, pipe: PathBuf, wayland: bool, cx: &mut App) {
    window
        .update(cx, |_, window, _| {
            window.on_next_frame(move |window, _| {
                window.on_next_frame(move |window, cx| {
                    let root = window.root::<RootView>().flatten().expect("the app has a root view");
                    let (core_work, undelivered) = root
                        .read(cx)
                        .smoke_work_counts()
                        .expect("the fixture stays open through the first draw");
                    eprintln!("The library drew with {core_work} core work and {undelivered} undelivered live query changes.");
                    fs::write(&pipe, "ready\n").unwrap();
                    if wayland {
                        if window.is_window_active() {
                            fs::write(pipe, "focused\n").unwrap();
                        } else {
                            root.update(cx, |_, cx| {
                                let mut pending = Some(pipe);
                                cx.observe_window_activation(window, move |_, window, _| {
                                    if window.is_window_active() {
                                        if let Some(pipe) = pending.take() {
                                            fs::write(pipe, "focused\n").unwrap();
                                        }
                                    }
                                })
                                .detach();
                            });
                        }
                    }
                });
            });
        })
        .unwrap();
}
