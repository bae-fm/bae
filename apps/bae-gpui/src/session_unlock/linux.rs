use futures_util::{stream, StreamExt};
use mpris_server::zbus::{self, Connection, OwnedObjectPath, Proxy};

const LOGIND: &str = "org.freedesktop.login1";

/// Sends once for each unlock that logind reports for the person's session.
pub(super) async fn watch(unlocked: async_channel::Sender<()>) -> zbus::Result<()> {
    let connection = Connection::system().await?;
    let manager = Proxy::new(
        &connection,
        LOGIND,
        "/org/freedesktop/login1",
        "org.freedesktop.login1.Manager",
    )
    .await?;
    // `auto` names the caller's session, or the person's graphical session for a program that
    // systemd started for them.
    let path: OwnedObjectPath = manager.call("GetSession", &("auto",)).await?;
    let session = Proxy::new(&connection, LOGIND, path, "org.freedesktop.login1.Session").await?;
    // `loginctl unlock-session` sends `Unlock`. GNOME's and KDE's lock screens send none, and
    // clear `LockedHint`.
    let asked = session.receive_signal("Unlock").await?.map(|_| ());
    let hinted = session.receive_property_changed::<bool>("LockedHint").await.filter_map(
        |change| async move {
            match change.get().await {
                Ok(locked) => (!locked).then_some(()),
                Err(error) => {
                    tracing::warn!(%error, "Could not read whether the session is locked");
                    None
                }
            }
        },
    );
    let mut unlocks = std::pin::pin!(stream::select(asked, hinted));
    while unlocks.next().await.is_some() {
        if unlocked.send(()).await.is_err() {
            break;
        }
    }
    Ok(())
}
