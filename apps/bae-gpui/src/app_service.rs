use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeMembersView, BridgeTrackBuffered,
};
use bae_gpui_bae_kit_services::{
    read_device_zone, CastStore, Library, LibraryHost, LibrarySessionHandle, PlaybackMirrors,
};
use bae_gpui_bae_kit_store::{
    follow_track_buffered, LatestFeed, LatestStream, ScreenSubscription, UnansweredCount,
};
use bae_gpui_services::file_panels::{
    FilePanel, FilePanelError, FilePanelResult, FilePanelSession, FilePanels,
};
use gpui::{
    div, AnyElement, App, AppContext, BackgroundExecutor, Context, Entity, IntoElement,
    ParentElement, Render, Styled, Task, Window,
};

pub(super) struct AppService<H: LibrarySessionHandle> {
    library: Library<H>,
    profile: Entity<CurrentProfile>,
    _playback: PlaybackMirrors,
    playback_reads: [ScreenSubscription; 8],
    casting: Entity<CastStore>,
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    media: Option<super::media_session::PlayerMediaSession>,
    _track_buffered: LatestStream<BridgeTrackBuffered>,
    buffered_read: LatestFeed<BridgeTrackBuffered>,
    zone_refresh: Option<Task<()>>,
    file_panel_session: FilePanelSession,
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    unanswered: UnansweredCount,
}

impl<H: LibrarySessionHandle> AppService<H> {
    pub(super) fn new(
        mut library: Library<H>,
        root: &super::RootView<impl LibraryHost<Handle = H>>,
        cx: &mut App,
    ) -> Self {
        library.register_artwork_analyzer(Box::new(root.artwork_analyzer.clone()));
        let source = library.subscribe_members_view();
        let unanswered = UnansweredCount::default();
        if let Some(error) = library.take_playback_zone_error() {
            super::diagnostics::log_failure("Read the playback time zone", &error);
        }
        let (track_buffered, buffered_read) = follow_track_buffered(
            library.feed_track_buffered(),
            |error, _| super::diagnostics::log_failure("Read buffered playback ranges", &error),
            cx,
        );
        let (playback, playback_reads) = library.playback_sources().follow(
            &unanswered,
            |operation, error| super::diagnostics::log_failure(operation, error),
            cx,
        );
        let profile = cx.new(|cx: &mut Context<CurrentProfile>| {
            cx.observe(&root.strings, |_, _, cx| cx.notify()).detach();
            cx.observe(&root.theme, |_, _, cx| cx.notify()).detach();
            let mut read = ScreenSubscription::default();
            read.start(
                source,
                &unanswered,
                cx,
                |profile, answer| match answer {
                    Err(error) => {
                        super::diagnostics::log_failure("Read the library's members", &error);
                        profile.members = Some(Err(error));
                    }
                    Ok(members) => profile.members = Some(Ok(members)),
                },
                |error| super::diagnostics::log_failure("Cancel the members read", &error),
            );
            CurrentProfile {
                read,
                strings: root.strings.clone(),
                theme: root.theme.clone(),
                members: None,
            }
        });
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        let media = root
            .media
            .and_then(|open| open(&library, &playback, root.strings.clone(), root.window, cx));
        Self {
            library,
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            media,
            profile,
            _playback: playback,
            playback_reads,
            casting: cx.new(|_| CastStore::default()),
            _track_buffered: track_buffered,
            buffered_read,
            zone_refresh: None,
            file_panel_session: FilePanelSession::default(),
            #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
            unanswered,
        }
    }

    #[cfg(any(test, all(debug_assertions, feature = "test-utils", target_os = "linux")))]
    pub(super) fn library(&self) -> &Library<H> {
        &self.library
    }

    #[cfg(any(test, all(debug_assertions, feature = "test-utils", target_os = "linux")))]
    pub(super) fn profile(&self) -> &Entity<CurrentProfile> {
        &self.profile
    }

    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub(super) fn unanswered_reads(&self) -> &UnansweredCount {
        &self.unanswered
    }

    pub(super) fn profile_view(&self) -> AnyElement {
        self.profile.clone().into_any_element()
    }

    pub(super) fn refresh_playback_zone(&mut self, cx: &App) {
        let zone = self.library.playback_zone();
        let refresh = read_device_zone(cx.background_executor());
        self.zone_refresh = Some(cx.foreground_executor().spawn(async move {
            match refresh.await {
                Ok(next) => zone.set(Some(next)),
                Err(error) => {
                    zone.set(None);
                    super::diagnostics::log_failure("Refresh the playback time zone", &error);
                }
            }
        }));
    }

    pub(super) fn open_file_panel<T: Send + 'static>(
        &self,
        panels: &mut FilePanels,
        panel: FilePanel<T>,
        strings: &Strings,
        complete: impl FnOnce(FilePanelResult<T>, &mut Window, &mut App) + 'static,
    ) -> Result<(), FilePanelError> {
        panels.open(&self.file_panel_session, panel, strings, complete)
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub(super) fn save_playback(&self) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        self.library.save_playback()
    }

    pub(super) fn close(
        self,
        background: BackgroundExecutor,
        progress: Option<Arc<H::Closing>>,
        cx: &mut App,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        #[cfg(any(target_os = "linux", target_os = "windows"))]
        let media = self.media.map(|media| media.close(cx));
        drop(self.file_panel_session);
        drop(self.zone_refresh);
        drop(self.buffered_read);
        self.casting.update(cx, CastStore::close);
        let end = self.profile.update(cx, |profile, _| profile.read.stop());
        let playback_ends = self.playback_reads.map(|mut read| read.stop());
        async move {
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if let Some(media) = media {
                media.await;
            }
            end.wait().await;
            for read in playback_ends {
                read.wait().await;
            }
            self.library.close(&background, progress).await
        }
    }
}

pub(super) struct CurrentProfile {
    read: ScreenSubscription,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    members: Option<Result<BridgeMembersView, BridgeError>>,
}

impl CurrentProfile {
    pub(super) fn line(&self, cx: &App) -> String {
        let strings = self.strings.read(cx);
        if let Some(answer) = &self.members {
            match answer {
                Ok(members) => {
                    if let Some(profile) =
                        members.own.as_ref().and_then(|member| member.profile.as_ref())
                    {
                        return profile.name.clone();
                    }
                }
                Err(error) => {
                    return error
                        .localized_line(strings)
                        .expect("a members read reports a diagnostic");
                }
            }
        }
        text!(strings, Person, "No name").into_owned()
    }
}

impl Render for CurrentProfile {
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let style = GpuiThemeTextStyle::BODY;
        div()
            .p(ThemeSpace::EDGE)
            .font(style.font())
            .text_size(style.size)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(self.line(cx))
    }
}
