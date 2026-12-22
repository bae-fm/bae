use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
};

use ashpd::{
    desktop::settings::Namespace,
    zbus::{self, connection::Builder, object_server::SignalEmitter, wire::Variant},
};

use super::*;

const PORTAL_NAME: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";

struct SessionBus(Child);

impl SessionBus {
    fn start() -> (Self, String) {
        let mut bus = Self(
            Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address=1"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("start the private session bus"),
        );
        let mut address = String::new();
        BufReader::new(bus.0.stdout.take().unwrap()).read_line(&mut address).unwrap();
        assert!(!address.trim().is_empty(), "the private bus must report its address");
        (bus, address.trim().to_owned())
    }
}

impl Drop for SessionBus {
    fn drop(&mut self) {
        if self.0.try_wait().expect("check the private session bus").is_none() {
            self.0.kill().expect("stop the private session bus");
            self.0.wait().expect("reap the private session bus");
        }
    }
}

struct Portal {
    gnome_animations: bool,
    reduced_motion: Option<u32>,
}

#[zbus::interface(name = "org.freedesktop.portal.Settings", crate = "ashpd::zbus")]
impl Portal {
    #[zbus(property)]
    fn version(&self) -> u32 {
        2
    }

    fn read_all(&self, namespaces: Vec<String>) -> HashMap<String, Namespace> {
        assert_eq!(namespaces, [APPEARANCE_NAMESPACE, GNOME_INTERFACE]);
        let mut values = HashMap::from([(
            GNOME_INTERFACE.to_owned(),
            HashMap::from([(ENABLE_ANIMATIONS.to_owned(), self.gnome_animations.into())]),
        )]);
        if let Some(motion) = self.reduced_motion {
            values.insert(
                APPEARANCE_NAMESPACE.to_owned(),
                HashMap::from([(REDUCED_MOTION_KEY.to_owned(), motion.into())]),
            );
        }
        values
    }

    #[zbus(signal)]
    async fn setting_changed(
        emitter: &SignalEmitter<'_>,
        namespace: &str,
        key: &str,
        value: Variant<'_>,
    ) -> zbus::Result<()>;
}

#[test]
fn portal_prefers_standard_motion_and_watches_changes() {
    let (_bus, address) = SessionBus::start();
    zbus::block_on(async {
        let server = Builder::address(address.as_str())
            .name(PORTAL_NAME)
            .serve_at(PORTAL_PATH, Portal { gnome_animations: false, reduced_motion: None })
            .build()
            .await
            .unwrap();
        let connection = Builder::address(address.as_str()).build().await.unwrap();
        let mut motion = DesktopMotion::from_portal(Settings::with_connection(connection)).await;
        assert_eq!(motion.initial, Some(true));

        let portal = server.object_server().interface::<_, Portal>(PORTAL_PATH).await.unwrap();
        portal.get_mut().await.reduced_motion = Some(0);
        Portal::setting_changed(
            portal.signal_emitter(),
            APPEARANCE_NAMESPACE,
            REDUCED_MOTION_KEY,
            0u32.into(),
        )
        .await
        .unwrap();
        assert_eq!(motion.changes.next().await, Some(false));

        {
            let mut settings = portal.get_mut().await;
            settings.reduced_motion = None;
            settings.gnome_animations = true;
        }
        Portal::setting_changed(
            portal.signal_emitter(),
            GNOME_INTERFACE,
            ENABLE_ANIMATIONS,
            true.into(),
        )
        .await
        .unwrap();
        assert_eq!(motion.changes.next().await, Some(false));

        portal.get_mut().await.gnome_animations = false;
        Portal::setting_changed(
            portal.signal_emitter(),
            GNOME_INTERFACE,
            ENABLE_ANIMATIONS,
            false.into(),
        )
        .await
        .unwrap();
        assert_eq!(motion.changes.next().await, Some(true));
    });
}
