//! The Appearance pane: the theme, tone and accent this computer draws the app
//! with, and how much the open album's head shows.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::SurfaceTone,
    BridgeAlbumHeadDetail, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    view_work_counter::ViewWorkCounter,
    GpuiAccentPicker, GpuiSection, PopUpChoose,
};
use bae_gpui_components::{AlbumSketchLevel, GpuiAlbumSketch, GpuiBox, GpuiPictureChoice};
use gpui::{
    BorrowAppContext, Context, FocusHandle, IntoElement, Render, SharedString, Subscription, Window,
};

use crate::{
    pane_column::{control_row, pane_column},
    row_pop_up::row_pop_up,
    setting_write::{SettingChoices, SettingWrite},
    settings_pane_parts::SettingsPaneParts,
};

pub(crate) struct GpuiSettingsAppearance<H: LibrarySessionHandle> {
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    theme_focus: FocusHandle,
    tone_focus: FocusHandle,
    /// The latest Detail choice, while any Detail write has not returned.
    chosen_detail: Option<HeldWhileWriting<BridgeAlbumHeadDetail>>,
    detail_choices: SettingChoices,
    _subscriptions: [Subscription; 4],
}

impl<H: LibrarySessionHandle + LibraryCalls> GpuiSettingsAppearance<H> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        library: Rc<Library<H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&parts.config, |_, _, cx| cx.notify()),
            cx.observe_global::<GpuiAppearancePreferences>(|_, cx| cx.notify()),
        ];
        Self {
            parts,
            library,
            theme_focus: cx.focus_handle(),
            tone_focus: cx.focus_handle(),
            chosen_detail: None,
            detail_choices: SettingChoices::default(),
            _subscriptions: subscriptions,
        }
    }

    /// Saves one appearance choice, which each window's theme follows.
    fn change_appearance(
        &mut self,
        change: impl FnOnce(&mut GpuiAppearance),
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let saved = cx.update_global::<GpuiAppearancePreferences, _>(|preferences, _| {
            preferences.change(change).map_err(|error| (preferences.path(), error))
        });
        let Err((path, error)) = saved else { return };
        self.parts.preference_not_saved(&path, &error, window, cx);
    }

    /// Writes how much the open album's head shows. A newer choice replaces this one while it
    /// waits for an earlier write, and core never gets it.
    fn choose_detail(&mut self, detail: BridgeAlbumHeadDetail, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_detail,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).album_head_detail,
        };
        let replaced = self.detail_choices.choose();
        let write = self.library.set_album_head_detail(detail, replaced);
        let parts = self.parts.clone();
        setting.save(self, detail, "Save the Detail choice", write, &parts, cx);
    }

    /// A pop-up of one appearance choice, which `set` writes into the others.
    #[expect(clippy::too_many_arguments, reason = "each names one part of the pop-up")]
    fn pop_up<V: Copy + PartialEq + 'static>(
        &self,
        id: &'static str,
        label: SharedString,
        focus: &FocusHandle,
        choices: Vec<(V, SharedString)>,
        selected: V,
        set: fn(&mut GpuiAppearance, V),
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        let choose: PopUpChoose<V> = Rc::new(cx.listener(move |pane, &value, window, cx| {
            pane.change_appearance(|appearance| set(appearance, value), window, cx)
        }));
        row_pop_up(
            Control::new(id, label, focus),
            choices,
            selected,
            choose,
            self.parts.presentations.clone(),
            self.parts.theme.read(cx).theme(),
        )
    }
}

impl<H: LibrarySessionHandle + LibraryCalls> Render for GpuiSettingsAppearance<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let appearance = cx.global::<GpuiAppearancePreferences>().appearance();
        let detail = self
            .chosen_detail
            .as_ref()
            .map_or_else(|| self.parts.config.read(cx).album_head_detail, |held| *held.value());

        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let theme_label: SharedString = text!(strings, Appearance, "Theme").into_owned().into();
        let tone_label: SharedString = text!(strings, Appearance, "Tone").into_owned().into();
        let accent_label: SharedString = text!(strings, Appearance, "Accent").into_owned().into();
        let detail_label: SharedString = text!(strings, Localizable, "Detail").into_owned().into();
        let unread = cx.global::<GpuiAppearancePreferences>().read_failure(strings);
        let modes =
            [GpuiAppearanceMode::System, GpuiAppearanceMode::Light, GpuiAppearanceMode::Dark]
                .map(|mode| (mode, mode_title(mode, strings)))
                .to_vec();
        let tones = SurfaceTone::CHOICES
            .iter()
            .map(|&tone| (tone, tone_title(tone, strings)))
            .collect::<Vec<_>>();
        let pictures = [
            (BridgeAlbumHeadDetail::Less, AlbumSketchLevel::Less),
            (BridgeAlbumHeadDetail::More, AlbumSketchLevel::More),
        ]
        .map(|(detail, level)| {
            let choice = Choice::new(detail_key(&detail), detail_title(&detail, strings));
            (choice, GpuiAlbumSketch(level).element(theme, strings).into_any_element())
        });

        let mode = self.pop_up(
            "settings-theme",
            theme_label.clone(),
            &self.theme_focus,
            modes,
            appearance.mode,
            |appearance, mode| appearance.mode = mode,
            cx,
        );
        let tone = self.pop_up(
            "settings-tone",
            tone_label.clone(),
            &self.tone_focus,
            tones,
            appearance.tone,
            |appearance, tone| appearance.tone = tone,
            cx,
        );
        let pane = cx.weak_entity();
        let accent = GpuiAccentPicker::element(
            "settings-accent",
            appearance.accent,
            theme,
            &self.parts.strings,
            move |accent, window, cx| {
                // The pane of a picked swatch is open.
                pane.update_unless_released(cx, |pane, cx| {
                    pane.change_appearance(|appearance| appearance.accent = accent, window, cx)
                });
            },
            window,
            cx,
        );
        let pane = cx.weak_entity();
        let pictures = GpuiPictureChoice {
            group: ChoiceGroup {
                id: "settings-detail".into(),
                label: detail_label.clone(),
                selected: Some(detail_key(&detail).into()),
                enabled: true,
                direction,
                theme,
            },
            choices: pictures.into(),
        }
        .element(
            move |key, _, cx| {
                let detail = [BridgeAlbumHeadDetail::Less, BridgeAlbumHeadDetail::More]
                    .into_iter()
                    .find(|detail| key.as_ref() == detail_key(detail))
                    .expect("the pictures name their choices");
                // The pane of a picked picture is open.
                pane.update_unless_released(cx, |pane, cx| pane.choose_detail(detail, cx));
            },
            window,
            cx,
        );

        let rows = [
            (theme_label, mode),
            (tone_label, tone),
            (accent_label, accent),
            (detail_label, pictures),
        ]
        .map(|(label, control)| control_row(label, Some(control)));
        // Why the saved choices can't be read, above the controls that replace them.
        let unread = unread.map(|failure| {
            let id = "settings-appearance-unread";
            let notice = self.parts.failure_notice(id, &failure, theme, window, cx);
            GpuiSection { eyebrow: None, title: None, content: notice, footer: None }
        });
        let strings = self.parts.strings.read(cx);
        let rows = GpuiBox { rows: rows.into(), empty: None }.element(theme, strings, window, cx);
        let section = GpuiSection {
            eyebrow: None,
            title: None,
            content: rows.into_any_element(),
            footer: None,
        };
        let sections = unread.into_iter().chain([section]).collect();
        pane_column("settings-pane-appearance", sections, theme, cx)
    }
}

fn mode_title(mode: GpuiAppearanceMode, strings: &Strings) -> SharedString {
    match mode {
        GpuiAppearanceMode::System => text!(strings, Appearance, "System"),
        GpuiAppearanceMode::Light => text!(strings, Appearance, "Light"),
        GpuiAppearanceMode::Dark => text!(strings, Appearance, "Dark"),
    }
    .into_owned()
    .into()
}

fn tone_title(tone: SurfaceTone, strings: &Strings) -> SharedString {
    match tone {
        SurfaceTone::Neutral => text!(strings, Appearance, "Neutral"),
        SurfaceTone::Slate => text!(strings, Appearance, "Slate"),
        SurfaceTone::Plum => text!(strings, Appearance, "Plum"),
        SurfaceTone::Midnight => text!(strings, Appearance, "Midnight"),
        SurfaceTone::Forest => text!(strings, Appearance, "Forest"),
        SurfaceTone::Sand => text!(strings, Appearance, "Sand"),
    }
    .into_owned()
    .into()
}

fn detail_key(detail: &BridgeAlbumHeadDetail) -> &'static str {
    match detail {
        BridgeAlbumHeadDetail::Less => "settings-detail-less",
        BridgeAlbumHeadDetail::More => "settings-detail-more",
    }
}

fn detail_title(detail: &BridgeAlbumHeadDetail, strings: &Strings) -> SharedString {
    match detail {
        BridgeAlbumHeadDetail::Less => text!(strings, Localizable, "album-head-detail.less"),
        BridgeAlbumHeadDetail::More => text!(strings, Localizable, "album-head-detail.more"),
    }
    .into_owned()
    .into()
}
