//! The program that starts bae's GPUI app on the platform it runs on.

fn main() {
    gpui_platform::application().run(|cx| {
        let opening = bae_gpui::open_window(cx);
        cx.spawn(async move |_| {
            // With no window the program has nothing to show, and it installs
            // no log subscriber, so it stops with the platform's reason.
            opening.await.expect("bae opens its window");
        })
        .detach();
        cx.activate(true);
    });
}
