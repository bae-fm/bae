use std::{future::Future, pin::Pin, time::Duration};

use ashpd::desktop::settings::{ReducedMotion, Settings, APPEARANCE_NAMESPACE, REDUCED_MOTION_KEY};
use futures_util::{future, stream, Stream, StreamExt};
use gpui::{App, BackgroundExecutor, Global, Task};

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;

const GNOME_INTERFACE: &str = "org.gnome.desktop.interface";
const ENABLE_ANIMATIONS: &str = "enable-animations";
const STARTUP_DEADLINE: Duration = Duration::from_secs(2);

pub struct DesktopMotion {
    initial: Option<bool>,
    changes: Pin<Box<dyn Stream<Item = bool> + Send>>,
}

struct MotionWatch {
    _task: Task<()>,
}

impl Global for MotionWatch {}

impl DesktopMotion {
    /// Read the initial value and subscribe before opening the player window.
    pub async fn read(executor: BackgroundExecutor) -> Self {
        match future::select(
            Box::pin(Self::from_portal(Settings::new())),
            executor.timer(STARTUP_DEADLINE),
        )
        .await
        {
            future::Either::Left((motion, _)) => motion,
            future::Either::Right(((), pending)) => {
                tracing::debug!("Start with ordinary motion while the desktop portal responds");
                let changes = stream::once(pending)
                    .flat_map(|motion| stream::iter(motion.initial).chain(motion.changes));
                Self::from_reader(None, changes)
            }
        }
    }

    async fn from_portal(settings: impl Future<Output = ashpd::Result<Settings>>) -> Self {
        match portal_motion(settings).await {
            Ok(motion) => motion,
            Err(error) => {
                tracing::debug!(%error, "The desktop portal could not report a motion preference");
                Self::from_reader(None, stream::empty())
            }
        }
    }

    pub fn from_reader(
        initial: Option<bool>,
        changes: impl Stream<Item = bool> + Send + 'static,
    ) -> Self {
        Self { initial, changes: Box::pin(changes) }
    }

    pub fn install(self, cx: &mut App) {
        cx.set_reduce_motion(self.initial.unwrap_or_default());
        let mut changes = self.changes;
        let task = cx.spawn(async move |cx| {
            while let Some(reduce_motion) = changes.next().await {
                cx.update(|cx| cx.set_reduce_motion(reduce_motion));
            }
        });
        cx.set_global(MotionWatch { _task: task });
    }
}

async fn portal_motion(
    settings: impl Future<Output = ashpd::Result<Settings>>,
) -> ashpd::Result<DesktopMotion> {
    let settings = settings.await?;
    let standard = settings
        .receive_setting_changed_with_args::<ReducedMotion>(
            APPEARANCE_NAMESPACE,
            REDUCED_MOTION_KEY,
        )
        .await?;
    let gnome = settings
        .receive_setting_changed_with_args::<bool>(GNOME_INTERFACE, ENABLE_ANIMATIONS)
        .await?;
    let signals = stream::select(Box::pin(standard.map(|_| ())), Box::pin(gnome.map(|_| ())));
    let (source, initial) = read_preference(&settings).await?;
    tracing::debug!(source, reduce_motion = ?initial, "Read the desktop's motion preference");
    let changes = stream::unfold((settings, signals), |(settings, mut signals)| async move {
        while signals.next().await.is_some() {
            // Read the current pair so a queued signal cannot replace a newer setting
            // and the GNOME fallback cannot override the standard key.
            match read_preference(&settings).await {
                Ok((_, reduced)) => {
                    return Some((reduced.unwrap_or_default(), (settings, signals)))
                }
                Err(error) => {
                    tracing::warn!(%error, "Could not read the changed motion preference")
                }
            }
        }
        None
    });
    Ok(DesktopMotion::from_reader(initial, changes))
}

async fn read_preference(settings: &Settings) -> ashpd::Result<(&'static str, Option<bool>)> {
    let mut preferences = settings.read_all(&[APPEARANCE_NAMESPACE, GNOME_INTERFACE]).await?;
    if let Some(value) =
        preferences.get_mut(APPEARANCE_NAMESPACE).and_then(|keys| keys.remove(REDUCED_MOTION_KEY))
    {
        let reduced = ReducedMotion::try_from(value)? == ReducedMotion::ReducedMotion;
        return Ok((APPEARANCE_NAMESPACE, Some(reduced)));
    }
    if let Some(value) =
        preferences.get_mut(GNOME_INTERFACE).and_then(|keys| keys.remove(ENABLE_ANIMATIONS))
    {
        let enabled = bool::try_from(value)?;
        return Ok((GNOME_INTERFACE, Some(!enabled)));
    }
    Ok(("No desktop motion setting", None))
}
