use std::{cell::Cell, future, rc::Rc};

use bae_gpui_services::app_error_alert::AppErrorAlert;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use bae_gpui_services::desktop_motion::DesktopMotion;
use gpui::{App, AppContext, Application, AsyncApp, Entity, Task, WindowHandle};

#[cfg(any(target_os = "linux", target_os = "windows"))]
use crate::updates::AppUpdates;
use crate::{
    diagnostics,
    instance::{Edition, Primary},
    launch_notice::{show_reopen_error, ReopenFailure},
    open_window, ApplicationServices, FirstRequest, QuitChange, RootView, Updates,
};

/// Run the elected player and retain its launch lock through shutdown.
pub fn run(
    application: Application,
    primary: Rc<Primary>,
    edition: Edition,
    services: ApplicationServices,
    reporter: diagnostics::Reporter,
    updates: impl FnOnce(&mut App) -> Updates + 'static,
    open: impl FnOnce(
            &mut App,
            ApplicationServices,
            diagnostics::Reporter,
            Entity<AppErrorAlert>,
            Updates,
        ) -> Task<gpui::Result<WindowHandle<RootView>>>
        + 'static,
) -> u8 {
    let status = Rc::new(Cell::new(0));
    let lifetime = Rc::clone(&primary);
    let launch_status = Rc::clone(&status);
    application.run(move |cx| {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        crate::media_session::DesktopMedia::install(edition, cx);
        let updates = updates(cx);
        cx.on_app_quit({
            let primary = Rc::clone(&primary);
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            let updates = updates.clone();
            move |_cx| {
                #[cfg(any(target_os = "linux", target_os = "windows"))]
                if let Some(updates) = &updates {
                    updates.read(_cx).begin_quit();
                }
                primary.set_accepting(false);
                tracing::info!(target: "bae_gpui", "Closing bae");
                future::ready(())
            }
        })
        .detach();
        // Each main window says when a quit starts and when one is cancelled.
        cx.observe_new::<RootView>({
            let primary = Rc::clone(&primary);
            move |_, _, cx| {
                let primary = Rc::clone(&primary);
                cx.subscribe_self(move |_, change: &QuitChange, _| {
                    primary.set_accepting(*change == QuitChange::Cancelled)
                })
                .detach();
            }
        })
        .detach();
        // The app's one error alert, which each main window shows.
        let alert = cx.new(AppErrorAlert::new);
        cx.spawn(async move |cx| {
            #[cfg(target_os = "linux")]
            let motion = {
                let executor = cx.background_executor().clone();
                executor.spawn(DesktopMotion::read(executor.clone())).await
            };
            let opened = cx.update(|cx| {
                #[cfg(target_os = "linux")]
                motion.install(cx);
                #[cfg(target_os = "windows")]
                DesktopMotion::install(cx);
                let opening =
                    open(cx, services.clone(), reporter.clone(), alert.clone(), updates.clone());
                cx.activate(true);
                finish_opening(cx, opening, launch_status)
            });
            if !opened.await {
                return;
            }
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if let Some(updates) = &updates {
                cx.update(|cx| updates.update(cx, AppUpdates::check_at_launch));
            }
            let received =
                receive_launches(cx, &primary, edition, services, &reporter, alert, updates).await;
            if let Err(error) = received {
                diagnostics::log_failure("Handle the desktop launch request", error.as_ref());
                cx.update(|cx| {
                    show_reopen_error(
                        cx,
                        edition,
                        ReopenFailure::ListenerStopped(error.as_ref()),
                        &reporter,
                    )
                });
            }
        })
        .detach();
    });
    drop(lifetime);
    status.get()
}

pub(super) fn finish_opening(
    cx: &mut App,
    opening: Task<gpui::Result<WindowHandle<RootView>>>,
    exit_status: Rc<Cell<u8>>,
) -> Task<bool> {
    cx.spawn(async move |cx| {
        if let Err(error) = opening.await {
            diagnostics::window_open_failed(error.as_ref());
            exit_status.set(1);
            cx.update(|cx| cx.quit());
            return false;
        }
        true
    })
}

async fn receive_launches(
    cx: &mut AsyncApp,
    primary: &Primary,
    edition: Edition,
    services: ApplicationServices,
    reporter: &diagnostics::Reporter,
    alert: Entity<AppErrorAlert>,
    updates: Updates,
) -> gpui::Result<()> {
    loop {
        let request = primary.next_request().await?;
        let activated = activate_main_window(cx, edition, |cx| {
            open_window(
                cx,
                Ok(()),
                reporter.clone(),
                services.clone(),
                alert.clone(),
                FirstRequest::Discover,
                updates.clone(),
            )
        })
        .await
        .and_then(|window| {
            window.update(cx, |root, _, cx| root.receive_open(request, edition, cx))
        });
        if let Err(error) = activated {
            diagnostics::window_open_failed(error.as_ref());
            cx.update(|cx| {
                show_reopen_error(cx, edition, ReopenFailure::Window(error.as_ref()), reporter)
            });
        }
    }
}

async fn activate_main_window(
    cx: &mut AsyncApp,
    edition: Edition,
    open: impl FnOnce(&mut App) -> Task<gpui::Result<WindowHandle<RootView>>>,
) -> gpui::Result<WindowHandle<RootView>> {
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
    window.update(cx, |_, window, _| {
        window.set_app_id(edition.app_id());
        window.activate_window();
    })?;
    Ok(window)
}

#[cfg(test)]
mod tests {
    use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs};
    use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
    use bae_gpui_work_budgets::WorkBudget;
    use gpui::{QuitMode, TestAppContext};

    use super::*;
    use crate::{open_window_with_locales, tests::install_test_appearance};

    #[gpui::test]
    async fn launch_activates_an_existing_window_and_recreates_a_closed_one(
        cx: &mut TestAppContext,
    ) {
        install_test_appearance(cx);
        let counter = cx.update(ViewWorkCounter::install);
        cx.update(|cx| cx.set_quit_mode(QuitMode::Explicit));
        let open = |cx: &mut App| {
            open_window_with_locales(
                cx,
                || Ok(LocalePreferences::default()),
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        };
        let window = cx.update(open).await.unwrap();
        let mut app = cx.to_async();
        cx.run_until_parked();
        counter.take();
        activate_main_window(&mut app, Edition::Bae, |_| panic!("reuse the window")).await.unwrap();
        cx.run_until_parked();
        WorkBudget::discrete("Activate the open window").check(&counter.take()).unwrap();
        cx.update(|cx| {
            assert_eq!(cx.active_window(), Some(window.into()));
            window.update(cx, |_, window, _| window.remove_window()).unwrap();
        });

        cx.run_until_parked();
        counter.take();
        activate_main_window(&mut app, Edition::Bae, open).await.unwrap();
        cx.run_until_parked();
        WorkBudget::discrete("Open the window again")
            .allow_draws(3, "A new window draws its first frame, and again as it activates")
            .check(&counter.take())
            .unwrap();
        cx.update(|cx| {
            assert_eq!(cx.windows().len(), 1);
            assert_ne!(cx.active_window(), Some(window.into()));
            assert!(cx.active_window().and_then(|window| window.downcast::<RootView>()).is_some());
        });
    }
}
