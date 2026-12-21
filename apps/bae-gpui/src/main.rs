//! The program that starts bae's GPUI app on the platform it runs on.

use bae_gpui_bae_kit::{
    diagnostics::{configure_diagnostics, BridgeDiagnosticsConfig, DesktopBugReporter},
    strings::MessageBugs,
};

fn main() {
    let _diagnostics =
        configure_diagnostics(BridgeDiagnosticsConfig::Disabled, Box::new(DesktopBugReporter));
    gpui_platform::application().run(|cx| {
        let opening =
            bae_gpui::open_window(cx, MessageBugs::new(DesktopBugReporter::report_message));
        cx.spawn(async move |_| {
            opening.await.expect("bae opens its window");
        })
        .detach();
        cx.activate(true);
    });
}
