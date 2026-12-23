//! The Appearance pane: the theme, tone and accent this computer draws the app
//! with, and how much the open album's head shows.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode, GpuiAppearancePreferences},
    bridge_words::DisplayError,
    diagnostics::error_preference_save,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme, SurfaceTone},
    BridgeAlbumHeadDetail, BridgeConfig, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    pop_up_entries,
    view_work_counter::ViewWorkCounter,
    GpuiAccentPicker, GpuiPopUpButton, GpuiRow, PopUpChoose, PopUpEntry, PopUpOption,
    Presentations,
};
use bae_gpui_components::{AlbumSketchLevel, BoxRow, GpuiAlbumSketch, GpuiBox, GpuiPictureChoice};
use bae_gpui_services::ui_store::UiStore;
use gpui::{
    div, AnyElement, BorrowAppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Window,
};

use crate::ReportFailure;

pub(crate) struct GpuiSettingsAppearance<H: LibrarySessionHandle> {
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    presentations: Entity<Presentations>,
    config: Entity<BridgeConfig>,
    library: Rc<Library<H>>,
    unanswered: UnansweredCount,
    ui: Entity<UiStore>,
    report: ReportFailure,
    theme_focus: FocusHandle,
    tone_focus: FocusHandle,
    /// The latest Detail choice, while any Detail write has not returned.
    chosen_detail: Option<HeldWhileWriting<BridgeAlbumHeadDetail>>,
    _subscriptions: [Subscription; 4],
}

impl<H: LibrarySessionHandle + LibraryCalls> GpuiSettingsAppearance<H> {
    /// The pane of one Settings window, which opens its menus over
    /// `presentations`.
    #[expect(clippy::too_many_arguments, reason = "each is one dependency of the pane")]
    pub(crate) fn new(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        presentations: Entity<Presentations>,
        config: Entity<BridgeConfig>,
        library: Rc<Library<H>>,
        unanswered: UnansweredCount,
        ui: Entity<UiStore>,
        report: ReportFailure,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.observe(&config, |_, _, cx| cx.notify()),
            cx.observe_global::<GpuiAppearancePreferences>(|_, cx| cx.notify()),
        ];
        Self {
            strings,
            theme,
            presentations,
            config,
            library,
            unanswered,
            ui,
            report,
            theme_focus: cx.focus_handle(),
            tone_focus: cx.focus_handle(),
            chosen_detail: None,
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
        error_preference_save(&path, &error);
        let strings = self.strings.read(cx);
        let line = text!(strings, Core, "ui.gpui.settings.appearance_not_saved");
        let error = DisplayError {
            detail: Some(error.to_string()),
            ..DisplayError::new(line.into_owned())
        };
        let window = window.window_handle().window_id();
        self.ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
    }

    /// Writes how much the open album's head shows. A write that a later choice
    /// replaced still runs, and still reports its failure, also after the pane
    /// has closed.
    fn choose_detail(&mut self, detail: BridgeAlbumHeadDetail, cx: &mut Context<Self>) {
        HeldWhileWriting::start(&mut self.chosen_detail, detail);
        let write = self.library.set_album_head_detail(detail);
        let mut sent = self.unanswered.command();
        let report = self.report.clone();
        cx.spawn(async move |pane, cx| {
            if let Err(error) = sent.run(write).await {
                cx.update(|cx| report("Save the Detail choice", &error, cx));
            }
            // A closed pane has no choice left to release.
            drop(pane.update(cx, |pane, cx| {
                let chosen = pane.chosen_detail.as_ref().map(|held| *held.value());
                // The picture already shows a choice that the read has answered.
                if HeldWhileWriting::end(&mut pane.chosen_detail)
                    && chosen != Some(pane.config.read(cx).album_head_detail)
                {
                    cx.notify();
                }
            }));
            drop(sent);
        })
        .detach();
        cx.notify();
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
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> AnyElement {
        let value = choices
            .iter()
            .find(|(choice, _)| *choice == selected)
            .map(|(_, title)| title.clone())
            .expect("the pop-up lists the selected choice");
        let pane = cx.weak_entity();
        let choose: PopUpChoose<V> = Rc::new(move |value, window, cx| {
            let value = *value;
            // The pane that opened the menu closed with its window.
            drop(pane.update(cx, |pane, cx| {
                pane.change_appearance(|appearance| set(appearance, value), window, cx)
            }));
        });
        GpuiPopUpButton {
            control: Control::new(id, label, focus),
            value,
            entries: Rc::new(move |_| {
                let entries = choices
                    .iter()
                    .map(|(value, title)| {
                        PopUpEntry::Option(PopUpOption {
                            title: title.clone(),
                            value: *value,
                            detail: None,
                        })
                    })
                    .collect();
                pop_up_entries(entries, &selected, choose.clone())
            }),
            native: false,
            width: None,
            stack: self.presentations.clone(),
            theme,
        }
        .into_any_element()
    }
}

impl<H: LibrarySessionHandle + LibraryCalls> Render for GpuiSettingsAppearance<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let appearance = cx.global::<GpuiAppearancePreferences>().appearance();
        let detail = self
            .chosen_detail
            .as_ref()
            .map_or_else(|| self.config.read(cx).album_head_detail, |held| *held.value());

        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let theme_label: SharedString = text!(strings, Appearance, "Theme").into_owned().into();
        let tone_label: SharedString = text!(strings, Appearance, "Tone").into_owned().into();
        let accent_label: SharedString = text!(strings, Appearance, "Accent").into_owned().into();
        let detail_label: SharedString = text!(strings, Localizable, "Detail").into_owned().into();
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
            theme,
            cx,
        );
        let tone = self.pop_up(
            "settings-tone",
            tone_label.clone(),
            &self.tone_focus,
            tones,
            appearance.tone,
            |appearance, tone| appearance.tone = tone,
            theme,
            cx,
        );
        let pane = cx.weak_entity();
        let accent = GpuiAccentPicker::element(
            "settings-accent",
            appearance.accent,
            theme,
            &self.strings,
            move |accent, window, cx| {
                // The pane of a picked swatch is open.
                drop(pane.update(cx, |pane, cx| {
                    pane.change_appearance(|appearance| appearance.accent = accent, window, cx)
                }));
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
                drop(pane.update(cx, |pane, cx| pane.choose_detail(detail, cx)));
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
        .map(|(label, control)| {
            let mut row = GpuiRow::new(label);
            row.controls.push(control);
            BoxRow::Row(Box::new(row))
        });
        let strings = self.strings.read(cx);
        let rows = GpuiBox { rows: rows.into(), empty: None }.element(theme, strings, window, cx);
        // Each pane scrolls by itself, from its own top.
        div().id("settings-pane-appearance").size_full().overflow_y_scroll().child(rows)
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
