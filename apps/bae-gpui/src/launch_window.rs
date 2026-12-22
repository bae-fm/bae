use std::{cell::Cell, future, rc::Rc};

use bae_gpui_bae_kit::{diagnostics::report_message, strings::MessageBugs};
use gpui::{App, Application, AsyncApp, EventEmitter, Task, WindowHandle};

use crate::{
    diagnostics,
    instance::{Edition, OpenRequest, Primary},
    open_window, RootView,
};

impl EventEmitter<OpenRequest> for RootView {}

/// Run the elected player and retain its launch lock through shutdown.
pub fn run(
    application: Application,
    primary: Rc<Primary>,
    edition: Edition,
    open: impl FnOnce(&mut App) -> Task<gpui::Result<WindowHandle<RootView>>> + 'static,
) -> u8 {
    let status = Rc::new(Cell::new(0));
    let lifetime = Rc::clone(&primary);
    let launch_status = Rc::clone(&status);
    application.run(move |cx| {
        cx.set_app_identity(edition.app_id(), edition.name());
        cx.on_app_quit({
            let primary = Rc::clone(&primary);
            move |_| {
                primary.set_accepting(false);
                tracing::info!(target: "bae_gpui", "Closing bae");
                future::ready(())
            }
        })
        .detach();
        let opening = open(cx);
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                diagnostics::window_open_failed(error.as_ref());
                launch_status.set(1);
                cx.update(|cx| cx.quit());
                return;
            }
            if let Err(error) = receive_launches(cx, &primary, edition).await {
                diagnostics::log_failure("Handle the desktop launch request", error.as_ref());
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    drop(lifetime);
    status.get()
}

async fn receive_launches(
    cx: &mut AsyncApp,
    primary: &Primary,
    edition: Edition,
) -> gpui::Result<()> {
    loop {
        let request = primary.next_request().await?;
        deliver_open_request(cx, edition, request, |cx| {
            open_window(cx, Ok(()), MessageBugs::new(report_message))
        })
        .await?;
    }
}

async fn deliver_open_request(
    cx: &mut AsyncApp,
    edition: Edition,
    request: OpenRequest,
    open: impl FnOnce(&mut App) -> Task<gpui::Result<WindowHandle<RootView>>>,
) -> gpui::Result<()> {
    let window = cx
        .update(|cx| {
            if let Some(window) =
                cx.windows().iter().find_map(|window| window.downcast::<RootView>())
            {
                Task::ready(Ok(window))
            } else {
                open(cx)
            }
        })
        .await?;
    window.update(cx, |_, window, cx| {
        window.set_app_id(edition.app_id());
        window.activate_window();
        cx.emit(request);
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use bae_gpui_bae_kit::strings::LocalePreferences;
    use gpui::{QuitMode, TestAppContext};

    use super::*;
    use crate::{open_window_with_locales, tests::install_test_appearance};

    #[gpui::test]
    async fn launch_activates_an_existing_window_and_recreates_a_closed_one(
        cx: &mut TestAppContext,
    ) {
        install_test_appearance(cx);
        cx.update(|cx| cx.set_quit_mode(QuitMode::Explicit));
        let open = |cx: &mut App| {
            open_window_with_locales(
                cx,
                || Ok(LocalePreferences::default()),
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        };
        let window = cx.update(open).await.unwrap();
        let observed = Rc::new(RefCell::new(Vec::new()));
        let _subscription = cx.update(|cx| {
            let root = window.root(cx).unwrap();
            cx.subscribe(&root, {
                let observed = Rc::clone(&observed);
                move |_, request: &OpenRequest, _| {
                    observed
                        .borrow_mut()
                        .push((request.directory.clone(), request.arguments.clone()));
                }
            })
        });
        let request = OpenRequest::from_launch(
            std::env::current_dir().unwrap(),
            ["--reset", "--squirrel-install", "--", "relative\nfolder", ""].map(Into::into),
        );
        let directory = request.directory.clone();
        let mut app = cx.to_async();
        deliver_open_request(&mut app, Edition::Bae, request, |_| panic!("reuse the window"))
            .await
            .unwrap();
        assert_eq!(
            *observed.borrow(),
            [(directory.clone(), vec!["relative\nfolder".into(), "".into()])]
        );
        cx.update(|cx| {
            assert_eq!(cx.active_window(), Some(window.into()));
            window.update(cx, |_, window, _| window.remove_window()).unwrap();
        });

        let request = OpenRequest { directory, arguments: Vec::new() };
        deliver_open_request(&mut app, Edition::Bae, request, open).await.unwrap();
        cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
            assert_ne!(cx.active_window(), Some(window.into()));
            assert!(cx.active_window().and_then(|window| window.downcast::<RootView>()).is_some());
        });
    }
}
