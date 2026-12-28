use super::*;

use bae_subsonic::{NotRunning, SubsonicStatus};

#[test]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
fn desktop_initialization_does_not_reenter_the_owned_runtime() {
    let (runtime, library, _tmp) = bae_app_base::test_libraries::runtime_with_open_library();

    runtime.block_on(async {
        let desktop = DesktopServices::start(
            &library,
            tokio::runtime::Handle::current(),
            Diagnostics::noop(),
        )
        .await;
        desktop.shutdown().await;
    });
}

#[test]
fn desktop_controller_calls_do_not_reenter_the_owned_runtime() {
    let (runtime, library, _tmp) = bae_app_base::test_libraries::runtime_with_open_library();
    let desktop = runtime.block_on(DesktopServices::start(
        &library,
        runtime.handle().clone(),
        Diagnostics::noop(),
    ));

    runtime.block_on(async {
        assert_eq!(
            desktop.subscribe_mcp_server_status().next().await.unwrap(),
            ServerStatus::Disabled
        );
        assert_eq!(desktop.subscribe_subsonic().next().await.unwrap().status, SubsonicStatus::Off);
        desktop.shutdown().await;
    });
}

/// The servers' stop ends the tasks that follow their settings and the
/// machine's addresses, so that no later change starts a server again.
#[test]
fn a_stop_ends_what_follows_the_servers_settings_and_addresses() {
    let (_library_runtime, library, _tmp) =
        bae_app_base::test_libraries::runtime_with_open_library();
    // The followers run on a runtime of their own, which counts them.
    let followers = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();

    followers.block_on(async {
        let desktop =
            DesktopServices::start(&library, followers.handle().clone(), Diagnostics::noop()).await;
        desktop.shutdown().await;
    });

    assert_eq!(followers.metrics().num_alive_tasks(), 0);
}

/// The Subsonic switch is what the person wants: it stays on while the server
/// can't run, the view says why, and the server starts once nothing stands in
/// the way, with the switch never having moved.
#[test]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
fn the_subsonic_switch_stays_on_while_the_server_cannot_run() {
    let (runtime, library, _tmp) = bae_app_base::test_libraries::runtime_with_open_library();
    runtime.block_on(async {
        let desktop = DesktopServices::start(
            &library,
            tokio::runtime::Handle::current(),
            Diagnostics::noop(),
        )
        .await;
        let subsonic = desktop.subscribe_subsonic();
        let next = || async { subsonic.next().await.expect("the view arrives") };
        assert_eq!(next().await.status, SubsonicStatus::Off);

        desktop.set_subsonic_enabled(true).await.unwrap();
        assert_eq!(
            next().await.status,
            SubsonicStatus::not_running(vec![
                NotRunning::MissingUsername,
                NotRunning::MissingPassword
            ])
        );
        assert!(library.manager().preferences().await.unwrap().subsonic.enabled);

        let occupied = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = occupied.local_addr().unwrap().port();
        desktop.set_subsonic_port(u32::from(port)).await.unwrap();
        desktop.set_subsonic_username("listener".to_string()).await.unwrap();
        desktop.set_subsonic_password("s3cret").await.unwrap();
        let view = loop {
            let view = next().await;
            if view.status == SubsonicStatus::not_running(vec![NotRunning::PortTaken]) {
                break view;
            }
        };
        assert!(view.password_saved);
        assert!(library.manager().preferences().await.unwrap().subsonic.enabled);

        // The server moves as its port changes: to a free port, then back.
        // Waiting for it to run at each makes each change one the settings
        // follower sees: two writes in a row can reach it as no change.
        drop(occupied);
        let free_port = {
            let spare = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            spare.local_addr().unwrap().port()
        };
        for port in [free_port, port] {
            desktop.set_subsonic_port(u32::from(port)).await.unwrap();
            let served = format!("http://localhost:{port}");
            loop {
                if matches!(
                    next().await.status,
                    SubsonicStatus::Running { addresses } if addresses[0].url == served
                ) {
                    break;
                }
            }
        }
        desktop.shutdown().await;
    });
}

/// Turning on a Subsonic server that is already on tries to start it again, as
/// *Retry* asks, with the password as the keyring holds it now.
#[test]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
fn turning_subsonic_on_again_tries_to_start_it() {
    let (runtime, library, _tmp) = bae_app_base::test_libraries::runtime_with_open_library();
    runtime.block_on(async {
        let desktop = DesktopServices::start(
            &library,
            tokio::runtime::Handle::current(),
            Diagnostics::noop(),
        )
        .await;
        let free_port = {
            let spare = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            spare.local_addr().unwrap().port()
        };
        desktop.set_subsonic_port(u32::from(free_port)).await.unwrap();
        desktop.set_subsonic_username("listener".to_string()).await.unwrap();
        desktop.set_subsonic_enabled(true).await.unwrap();
        let without_password = SubsonicStatus::not_running(vec![NotRunning::MissingPassword]);
        let subsonic = desktop.subscribe_subsonic();
        while subsonic.next().await.expect("the view arrives").status != without_password {}

        // Stored past the server, so nothing has told it to read it.
        library.secrets().set_subsonic_password("s3cret".to_string()).await.unwrap();
        desktop.set_subsonic_enabled(true).await.unwrap();

        let view = desktop.subscribe_subsonic().next().await.expect("the view arrives");
        assert!(matches!(view.status, SubsonicStatus::Running { .. }), "{:?}", view.status);
        desktop.shutdown().await;
    });
}
