//! The program that starts bae's GPUI app on the platform it runs on.

use bae_gpui_bae_kit::{
    diagnostics::{configure_app_logging, report_launch, report_message},
    strings::MessageBugs,
};

fn main() {
    configure_app_logging();
    gpui_platform::application().run(|cx| {
        let opening = bae_gpui::open_window(cx, MessageBugs::new(report_message));
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                report_launch(&format!("{error:#}"));
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
}
