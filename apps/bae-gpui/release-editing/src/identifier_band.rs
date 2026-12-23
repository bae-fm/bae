//! A run's identifiers as one wrapping band of chips.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{sample_rate_text, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiWindowTheme, ThemeRadius, ThemeSpace},
    BridgeBarcodeStep, BridgeCatalogStep, BridgeChipLook, BridgeChipState, BridgeDiscIdRow,
    BridgeDiscIdStep, BridgeIdentifyRun, BridgeIsrcStep, BridgeLookupChoiceEdit, BridgeLookupState,
    BridgeNotAskedReason, BridgeSearchStep, BridgeSignalValueRow,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    view_work_counter::ViewWorkCounter,
    Presentations, StatusChip, WindowAction,
};
use bae_gpui_search_signals::Signal;
use gpui::{
    div, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    identifier_chip::{
        keyed_focus, ChipContent, ChipTrailing, ChipWait, GpuiIdentifierChip, IdentifierChipStyle,
        IdentifierChipValues,
    },
    title_search_chip::{CommitTitleSearch, TitleSearch, TitleSearchChip},
};

/// What a press or a committed field in the band does.
#[derive(Clone)]
pub struct IdentifierBandActions {
    /// Change what the run asks about or counts.
    pub edit: Rc<dyn Fn(BridgeLookupChoiceEdit, &mut Window, &mut App)>,
    /// Ask again only the lookups that failed.
    pub retry_failed: WindowAction,
}

/// What of its window the band draws with.
#[derive(Clone)]
pub struct IdentifierBandWindow {
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
    pub stack: Entity<Presentations>,
}

/// The catalog numbers nothing confirmed, as core hands them over, and what the band draws of
/// them.
pub struct CatalogCandidateFold {
    pub values: Vec<String>,
    /// How many numbers core counts, which the button shows.
    pub count: u32,
}

impl CatalogCandidateFold {
    /// The catalog numbers the folder offers that are not in effect, as core lists them.
    pub fn of(run: &BridgeIdentifyRun) -> Self {
        match &run.catalog {
            BridgeCatalogStep::Numbers { candidates, candidate_count, .. } => Self {
                values: candidates.iter().map(|candidate| candidate.value.clone()).collect(),
                count: *candidate_count,
            },
            BridgeCatalogStep::NoneFound => Self { values: Vec::new(), count: 0 },
        }
    }

    /// The numbers drawn as chips: none while folded.
    pub fn shown(&self, expanded: bool) -> &[String] {
        if expanded {
            &self.values
        } else {
            &[]
        }
    }

    /// The button's words, with the count while folded; `None` with no number to fold.
    pub fn button_title(&self, expanded: bool, strings: &Strings) -> Option<String> {
        if self.count == 0 {
            return None;
        }
        let title = if expanded {
            text!(strings, Localizable, "Show fewer")
        } else {
            text!(strings, Localizable, "+%lld more", self.count)
        };
        Some(title.into_owned())
    }
}

/// The run as one wrapping band of chips: Disc ID, Barcode, Catalog #, ISRC, the title
/// search, then the catalog numbers nothing confirmed folded behind their count, each in the
/// look of what its lookups found. The band reads nothing: its caller shows it each run.
pub struct GpuiIdentifierBand {
    run: BridgeIdentifyRun,
    /// Off while the pane around the band is off.
    enabled: bool,
    lists_catalog_candidates: bool,
    actions: IdentifierBandActions,
    window: IdentifierBandWindow,
    title: Option<Entity<TitleSearchChip>>,
}

impl GpuiIdentifierBand {
    pub fn new(
        run: BridgeIdentifyRun,
        actions: IdentifierBandActions,
        band_window: IdentifierBandWindow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = title_search(&run.search, &actions.retry_failed);
        let title = search.map(|search| title_chip(search, &actions, &band_window, window, cx));
        Self {
            run,
            enabled: true,
            lists_catalog_candidates: false,
            actions,
            window: band_window,
            title,
        }
    }

    /// Draw `run`.
    pub fn show(&mut self, run: BridgeIdentifyRun, window: &mut Window, cx: &mut Context<Self>) {
        match (title_search(&run.search, &self.actions.retry_failed), &self.title) {
            (Some(search), Some(title)) => {
                title.update(cx, |title, cx| title.show(search, window, cx));
            }
            (Some(search), None) => {
                let title = title_chip(search, &self.actions, &self.window, window, cx);
                title.update(cx, |title, cx| title.set_enabled(self.enabled, window, cx));
                self.title = Some(title);
            }
            (None, _) => self.title = None,
        }
        self.run = run;
        cx.notify();
    }

    /// Turn the band's controls off or on, as the pane around it is.
    pub fn set_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.enabled = enabled;
        if let Some(title) = &self.title {
            title.update(cx, |title, cx| title.set_enabled(enabled, window, cx));
        }
        cx.notify();
    }

    /// List the catalog numbers that nothing confirmed, or fold them again.
    pub fn set_lists_catalog_candidates(&mut self, lists: bool, cx: &mut Context<Self>) {
        self.lists_catalog_candidates = lists;
        cx.notify();
    }

    /// A press that sends `edit`.
    fn sends(&self, edit: BridgeLookupChoiceEdit) -> WindowAction {
        let send = self.actions.edit.clone();
        Rc::new(move |window, cx| send(edit.clone(), window, cx))
    }

    fn disc_id_chips(&self, strings: &Strings) -> Vec<GpuiIdentifierChip> {
        let id = SharedString::from("identifier-disc");
        let label = SharedString::from(Signal::DiscId.label(strings));
        let empty = |help: Option<SharedString>| {
            let mut chip = GpuiIdentifierChip::dash(id.clone(), label.clone(), ChipContent::Empty);
            chip.help = help;
            chip
        };
        match &self.run.disc_id {
            BridgeDiscIdStep::Reading => vec![reading_chip(id.clone(), label.clone())],
            BridgeDiscIdStep::Absent => {
                vec![empty(Some(words(text!(strings, Localizable, "No LOG or CUE in the folder"))))]
            }
            // The CUE's audio is at a rate no CD holds, so no Disc ID was read.
            BridgeDiscIdStep::NotCdAudio { sample_rate_hz } => {
                let help = sample_rate_hz.map(|hz| {
                    let rate = sample_rate_text(i64::from(hz), strings);
                    words(text!(
                        strings,
                        Localizable,
                        "Not read: the audio is %@, which no CD holds",
                        &rate
                    ))
                });
                vec![empty(help)]
            }
            BridgeDiscIdStep::Read { discs } => {
                discs.iter().map(|disc| self.disc_id_chip(&label, disc, strings)).collect()
            }
        }
    }

    fn disc_id_chip(
        &self,
        label: &SharedString,
        disc: &BridgeDiscIdRow,
        strings: &Strings,
    ) -> GpuiIdentifierChip {
        let id = SharedString::from(format!("identifier-disc-{}", disc.disc_id));
        let content = ChipContent::Value(disc.disc_id.clone().into());
        // Only Settings can switch on the catalog that answers Disc IDs.
        if matches!(
            disc.lookup,
            BridgeLookupState::NotAsked { reason: BridgeNotAskedReason::NoCatalog }
        ) {
            return GpuiIdentifierChip::dash(id, label.clone(), content);
        }
        let help = match disc.chip.look {
            BridgeChipLook::Off => text!(strings, Localizable, "Ask about this Disc ID again"),
            BridgeChipLook::On | BridgeChipLook::Found => {
                text!(strings, Localizable, "Leave this Disc ID out of the run")
            }
        };
        self.toggle(
            id,
            label.clone(),
            content,
            &disc.chip,
            words(help),
            BridgeLookupChoiceEdit::ToggleDiscId,
        )
    }

    /// A chip that leaves its identifier out of the run or puts it back.
    fn toggle(
        &self,
        id: SharedString,
        label: SharedString,
        content: ChipContent,
        chip: &BridgeChipState,
        help: SharedString,
        edit: BridgeLookupChoiceEdit,
    ) -> GpuiIdentifierChip {
        GpuiIdentifierChip {
            id,
            label,
            content,
            style: chip.look.into(),
            trailing: ChipTrailing::of_lookups(&chip.trailing, &self.actions.retry_failed),
            help: Some(help),
            press: Some(self.sends(edit)),
            enabled: true,
        }
    }

    fn barcode_chips(&self, strings: &Strings) -> Vec<GpuiIdentifierChip> {
        let id = SharedString::from("identifier-barcode");
        let label = SharedString::from(Signal::Barcode.label(strings));
        let empty = |help| {
            let mut chip = GpuiIdentifierChip::dash(id.clone(), label.clone(), ChipContent::Empty);
            chip.help = Some(help);
            chip
        };
        match &self.run.barcode {
            BridgeBarcodeStep::Absent => {
                vec![empty(words(text!(strings, Localizable, "No barcode source")))]
            }
            BridgeBarcodeStep::NoCodes => {
                vec![empty(words(text!(strings, Localizable, "No barcode on the artwork")))]
            }
            BridgeBarcodeStep::Rows { rows } => rows
                .iter()
                .map(|row| {
                    let help = if row.excluded {
                        text!(strings, Localizable, "Ask about this barcode again")
                    } else {
                        text!(strings, Localizable, "Leave this barcode out of the run")
                    };
                    let edit = BridgeLookupChoiceEdit::ToggleBarcode { code: row.value.clone() };
                    self.value_toggle("identifier-barcode", &label, row, words(help), edit)
                })
                .collect(),
        }
    }

    fn value_toggle(
        &self,
        id: &str,
        label: &SharedString,
        row: &BridgeSignalValueRow,
        help: SharedString,
        edit: BridgeLookupChoiceEdit,
    ) -> GpuiIdentifierChip {
        self.toggle(
            format!("{id}-{}", row.value).into(),
            label.clone(),
            ChipContent::Value(row.value.clone().into()),
            &row.chip,
            help,
            edit,
        )
    }

    /// A chip per number in effect, then each number left out, an off chip.
    fn catalog_chips(&self, strings: &Strings) -> Vec<GpuiIdentifierChip> {
        let label = words(text!(strings, Localizable, "Catalog #"));
        match &self.run.catalog {
            BridgeCatalogStep::NoneFound => {
                let mut chip = GpuiIdentifierChip::dash(
                    "identifier-catalog".into(),
                    label,
                    ChipContent::Empty,
                );
                chip.help = Some(words(text!(strings, Localizable, "None found")));
                vec![chip]
            }
            BridgeCatalogStep::Numbers { rows, .. } => rows
                .iter()
                .map(|row| {
                    let help = if row.excluded {
                        text!(strings, Localizable, "Put this catalog number back in the run")
                    } else {
                        text!(strings, Localizable, "Take this catalog number out of the run")
                    };
                    let edit =
                        BridgeLookupChoiceEdit::ToggleDiscounted { number: row.value.clone() };
                    self.value_toggle("identifier-catalog", &label, row, words(help), edit)
                })
                .collect(),
        }
    }

    /// One chip for every code the files' tags carry, asked of MusicBrainz in one search.
    fn isrc_chip(&self, strings: &Strings) -> GpuiIdentifierChip {
        let id = SharedString::from("identifier-isrc");
        let label = SharedString::from(Signal::Isrc.label(strings));
        match &self.run.isrc {
            BridgeIsrcStep::Reading => reading_chip(id, label),
            BridgeIsrcStep::Absent => {
                let mut chip = GpuiIdentifierChip::dash(id, label, ChipContent::Empty);
                chip.help = Some(words(text!(strings, Localizable, "No ISRC in the files’ tags")));
                chip
            }
            BridgeIsrcStep::Read { shown, more_count, isrcs, lookup, chip } => {
                let content = ChipContent::Values(IdentifierChipValues {
                    shown: shown.clone(),
                    more_count: *more_count,
                    all: isrcs.clone(),
                });
                // Only Settings can switch on the catalog that answers ISRCs.
                if matches!(lookup, BridgeLookupState::NotAsked { .. }) {
                    return GpuiIdentifierChip::dash(id, label, content);
                }
                GpuiIdentifierChip {
                    id,
                    label,
                    content,
                    style: chip.look.into(),
                    trailing: ChipTrailing::of_lookups(&chip.trailing, &self.actions.retry_failed),
                    help: None,
                    press: None,
                    enabled: true,
                }
            }
        }
    }

    /// A catalog number the folder offers that is not in effect: an off chip that puts the
    /// number into the run.
    fn candidate_chip(&self, number: &str, strings: &Strings) -> GpuiIdentifierChip {
        GpuiIdentifierChip {
            id: format!("identifier-candidate-{number}").into(),
            label: words(text!(strings, Localizable, "Catalog #")),
            content: ChipContent::Value(number.to_owned().into()),
            style: IdentifierChipStyle::Off,
            trailing: ChipTrailing::Nothing,
            help: Some(words(text!(strings, Localizable, "Look this catalog number up"))),
            press: Some(
                self.sends(BridgeLookupChoiceEdit::ChooseCatalog { number: number.to_owned() }),
            ),
            enabled: true,
        }
    }

    /// The button that lists the catalog numbers nothing confirmed, or folds them again.
    fn candidates_button(
        &self,
        title: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = self.window.theme.read(cx).theme();
        let focus = keyed_focus("identifier-candidates".into(), window, cx);
        let strings = self.window.strings.read(cx);
        let help = words(text!(
            strings,
            Localizable,
            "Catalog numbers found in the folder that no release confirms"
        ));
        let control =
            Control::new("identifier-candidates", title.clone(), &focus).enabled(self.enabled);
        let chip = StatusChip { label: title.into(), tone: StatusTone::Neutral, icon: None };
        let button = control
            .element(div(), Role::Button, theme)
            .aria_expanded(self.lists_catalog_candidates)
            .aria_description(help.clone())
            .tooltip(help_tip(help, theme))
            .child(chip.element(theme, strings, cx));
        // The button sets what it will do when pressed.
        let expands = !self.lists_catalog_candidates;
        let band = cx.entity().downgrade();
        control.pressed_button(
            button,
            false,
            move |_, cx| {
                // A press can arrive as the band closes, which leaves nothing to list.
                let _closed =
                    band.update(cx, |band, cx| band.set_lists_catalog_candidates(expands, cx));
            },
            cx,
        )
    }
}

impl Render for GpuiIdentifierBand {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.window.theme.read(cx).theme();
        let stack = self.window.stack.clone();
        let words_of = self.window.strings.clone();
        let strings = words_of.read(cx);
        let fold = CatalogCandidateFold::of(&self.run);
        let mut chips = self.disc_id_chips(strings);
        chips.extend(self.barcode_chips(strings));
        chips.extend(self.catalog_chips(strings));
        chips.push(self.isrc_chip(strings));
        let candidates: Vec<_> = fold
            .shown(self.lists_catalog_candidates)
            .iter()
            .map(|number| self.candidate_chip(number, strings))
            .collect();
        let title = fold.button_title(self.lists_catalog_candidates, strings);
        let enabled = self.enabled;
        let mut draw = |mut chip: GpuiIdentifierChip| {
            chip.enabled = enabled;
            chip.element(theme, &words_of, &stack, window, cx)
        };
        let chips: Vec<_> = chips.into_iter().map(&mut draw).collect();
        let candidates: Vec<_> = candidates.into_iter().map(&mut draw).collect();
        let button = title.map(|title| self.candidates_button(title, window, cx));
        let scanning = self.run.reading_artwork.then(|| {
            div()
                .flex_none()
                .px(ThemeSpace::COMPACT)
                .py(ThemeSpace::LINE)
                .rounded(ThemeRadius::CHIP)
                .bg(theme.color(GpuiThemeColor::HOVER))
                .child(ChipWait::ReadingArtwork.element(theme, words_of.read(cx), cx))
        });
        div()
            .id("identifier-band")
            .debug_selector(|| "identifier-band".into())
            .flex()
            .flex_wrap()
            .items_start()
            .w_full()
            .gap(ThemeSpace::COMPACT)
            .children(chips)
            .children(self.title.clone())
            .children(candidates)
            .children(button)
            .children(scanning)
    }
}

fn words(text: std::borrow::Cow<'static, str>) -> SharedString {
    text.into_owned().into()
}

/// A chip whose value bae is still reading off the folder.
fn reading_chip(id: SharedString, label: SharedString) -> GpuiIdentifierChip {
    GpuiIdentifierChip {
        id,
        label,
        content: ChipContent::Empty,
        style: IdentifierChipStyle::On,
        trailing: ChipTrailing::Wait(ChipWait::Reading),
        help: None,
        press: None,
        enabled: true,
    }
}

/// What the title search chip shows of a run's search. A run whose identifiers answered, or
/// that has no title to search by, searched by no title, so the band draws no title search.
fn title_search(step: &BridgeSearchStep, retry: &WindowAction) -> Option<TitleSearch> {
    match step {
        BridgeSearchStep::NotNeeded => None,
        BridgeSearchStep::Waiting { album, artist } => Some(TitleSearch {
            album: album.clone(),
            artist: artist.clone(),
            style: IdentifierChipStyle::On,
            waiting: true,
            trailing: ChipTrailing::Wait(ChipWait::Waiting),
        }),
        BridgeSearchStep::Searched { album, artist, chip } => Some(TitleSearch {
            album: album.clone(),
            artist: artist.clone(),
            style: chip.look.into(),
            waiting: false,
            trailing: ChipTrailing::of_lookups(&chip.trailing, retry),
        }),
    }
}

fn title_chip(
    search: TitleSearch,
    actions: &IdentifierBandActions,
    band_window: &IdentifierBandWindow,
    window: &mut Window,
    cx: &mut Context<GpuiIdentifierBand>,
) -> Entity<TitleSearchChip> {
    let edit = actions.edit.clone();
    let commit: CommitTitleSearch = Rc::new(move |album, artist, window, cx| {
        edit(BridgeLookupChoiceEdit::SearchBy { album, artist }, window, cx)
    });
    let (theme, strings) = (band_window.theme.clone(), band_window.strings.clone());
    cx.new(|cx| TitleSearchChip::new(search, commit, theme, strings, window, cx))
}
