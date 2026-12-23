//! A track's Credits, the popover its menu's Credits entry opens.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, LocalizedFailure, NameSentence, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork, BridgeError, BridgeTrackCredits,
    BridgeWorksHeading,
};
use bae_gpui_bae_kit_services::{AlbumDetailsReads, DetailReader};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_bae_kit_views::{
    error_details_alert, shot_elements::shot_text, view_work_counter::ViewWorkCounter, GpuiDivider,
    GpuiErrorDetailsText, GpuiNotice, GpuiPopover, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening, PopoverPlacement, PopoverRequest, Presentations,
};
use bae_gpui_components::GpuiLinkText;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, AppContext, Bounds, Context, ElementId,
    Entity, EventEmitter, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, Role, SharedString, StatefulInteractiveElement, Styled, WeakEntity, Window,
};

use crate::{GpuiCreditSection, GpuiPeopleText, OpenLink};

/// Opens the page of the work with this id.
pub type OpenWork = Rc<dyn Fn(String, &mut Window, &mut App)>;

/// The width of the popover's content.
const WIDTH: Pixels = px(420.);
/// The column of a row's name, or of a work's title.
const NAME_COLUMN: Pixels = px(190.);

/// The track's title with its number under it, then its work and the credits
/// that cover it, as core grouped them.
pub struct GpuiTrackCreditsFace<'a> {
    pub credits: &'a BridgeTrackCredits,
    pub open_link: OpenLink,
    pub open_work: OpenWork,
    pub theme: GpuiTheme,
}

impl GpuiTrackCreditsFace<'_> {
    pub fn element(&self, strings: &Strings, window: &Window, cx: &App) -> AnyElement {
        let secondary = self.theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let number =
            text!(strings, Localizable, "Track %@", &self.credits.position_text).into_owned();
        let head = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(
                GpuiThemeTextStyle::HEADING
                    .styled_div(true)
                    .child(shot_text(self.credits.title.clone(), cx)),
            )
            .child(div().text_color(secondary).child(shot_text(number, cx)));
        let sections: Vec<AnyElement> = self
            .credits
            .sections
            .iter()
            .enumerate()
            .map(|(index, section)| self.section(index, section, strings, window, cx))
            .collect();
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("track-credits-scroll")
            .max_h(GpuiPopover::BODY_HEIGHT)
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .child(head)
            .child(div().flex().flex_col().gap(ThemeSpace::EDGE).children(sections))
            .into_any_element()
    }

    fn section(
        &self,
        index: usize,
        section: &BridgeCreditsSection,
        strings: &Strings,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let (title, rows) = match section {
            BridgeCreditsSection::Musicians { credits } => (
                text!(strings, Localizable, "Musicians"),
                self.credit_rows(index, credits, strings, window, cx),
            ),
            BridgeCreditsSection::Production { credits } => (
                text!(strings, Localizable, "Production"),
                self.credit_rows(index, credits, strings, window, cx),
            ),
            BridgeCreditsSection::Other { credits } => (
                text!(strings, Localizable, "Other"),
                self.credit_rows(index, credits, strings, window, cx),
            ),
            BridgeCreditsSection::Works { heading, works } => (
                match heading {
                    BridgeWorksHeading::Work => text!(strings, Localizable, "Work"),
                    BridgeWorksHeading::Works => text!(strings, Localizable, "Works"),
                },
                works
                    .iter()
                    .enumerate()
                    .map(|(row, work)| self.work_row(index, row, work, strings, window))
                    .collect(),
            ),
        };
        GpuiCreditSection {
            id: ElementId::NamedInteger("track-credits-section".into(), index as u64),
            title: title.into_owned().into(),
            rows,
        }
        .into_any_element()
    }

    /// Rows of names with what each did. A track's credits cover the track, so
    /// they have no column of tracks.
    fn credit_rows(
        &self,
        section: usize,
        credits: &[BridgeDetailsCredit],
        strings: &Strings,
        window: &Window,
        cx: &App,
    ) -> Vec<AnyElement> {
        credits
            .iter()
            .enumerate()
            .map(|(row, credit)| {
                let id: SharedString = format!("track-credit-{section}-{row}").into();
                let names = GpuiPeopleText {
                    id: id.clone(),
                    sentence: NameSentence::people(&credit.people, None, strings),
                    theme: self.theme,
                    open: self.open_link.clone(),
                };
                let role = shot_text(credit.role.text(strings), cx);
                self.row(id, 0, names.into_any_element(), role, window)
            })
            .collect()
    }

    /// A work's title, which opens its page, with its composers.
    fn work_row(
        &self,
        section: usize,
        row: usize,
        work: &BridgeDetailsWork,
        strings: &Strings,
        window: &Window,
    ) -> AnyElement {
        let id: SharedString = format!("track-credit-{section}-{row}").into();
        let page = work.page_work_id.clone();
        let open = self.open_work.clone();
        let title = GpuiLinkText {
            id: ElementId::NamedInteger("track-credits-work".into(), row as u64),
            text: work.title.clone().into(),
            tint: None,
            theme: self.theme,
            open: Rc::new(move |window, cx| open(page.clone(), window, cx)),
        };
        let composers = div().when_some(work.composers.as_ref(), |role, composers| {
            role.child(GpuiPeopleText {
                id: id.clone(),
                sentence: NameSentence::people(&composers.people, None, strings),
                theme: self.theme,
                open: self.open_link.clone(),
            })
        });
        let title = div().flex().child(title);
        self.row(id, work.depth, title.into_any_element(), composers.into_any_element(), window)
    }

    /// One row under a hairline: the name, then the role beside it.
    fn row(
        &self,
        id: SharedString,
        depth: u32,
        name: AnyElement,
        role: AnyElement,
        window: &Window,
    ) -> AnyElement {
        div()
            .id(ElementId::Name(id))
            .role(Role::Group)
            .flex()
            .flex_col()
            .child(GpuiDivider::horizontal().element(self.theme, window))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(ThemeSpace::GROUP)
                    .py(ThemeSpace::COMPACT)
                    .child(
                        div()
                            .flex_none()
                            .w(NAME_COLUMN)
                            // A part stands in from the work it belongs to.
                            .pl(ThemeSpace::EDGE * depth as f32)
                            .child(name),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(role),
                    ),
            )
            .into_any_element()
    }
}

/// The popover closes: a press opened a page, or the track left the library.
struct CloseCredits;

/// The window's parts a Credits popover opens with.
pub struct TrackCreditsParts {
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
    pub open_link: OpenLink,
    pub open_work: OpenWork,
    pub on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

/// A track's Credits, which follow the track's own live read while the popover
/// is open.
pub struct GpuiTrackCredits {
    /// Keeps the read open while the popover is.
    _reader: DetailReader<BridgeTrackCredits>,
    answer: Option<Result<BridgeTrackCredits, DisplayError>>,
    open_link: OpenLink,
    open_work: OpenWork,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    focus: FocusHandle,
    /// Where a failed read's Details opens its causes; the popover is in this
    /// stack, so it holds the stack weakly.
    stack: WeakEntity<Presentations>,
    details_focus: FocusHandle,
}

impl EventEmitter<CloseCredits> for GpuiTrackCredits {}

impl GpuiTrackCredits {
    /// Show the Credits of `track` in a popover under the control at `anchor`.
    pub fn open(
        reads: &impl AlbumDetailsReads,
        track: String,
        anchor: Bounds<Pixels>,
        parts: TrackCreditsParts,
        unanswered: &UnansweredCount,
        window: &mut Window,
        cx: &mut App,
    ) {
        let TrackCreditsParts { stack, theme, strings, open_link, open_work, on_cancel_error } =
            parts;
        let weak_stack = stack.downgrade();
        let credits = cx.new(|cx: &mut Context<Self>| {
            // A press on a name or a work closes the popover before it opens
            // the page.
            let closes = cx.weak_entity();
            let open_link: OpenLink = Rc::new({
                let closes = closes.clone();
                move |link, window, cx| {
                    drop(closes.update(cx, |_, cx| cx.emit(CloseCredits)));
                    open_link(link, window, cx);
                }
            });
            let open_work: OpenWork = Rc::new(move |work, window, cx| {
                drop(closes.update(cx, |_, cx| cx.emit(CloseCredits)));
                open_work(work, window, cx);
            });
            let mut reader = DetailReader::default();
            let opened = reader.show_with_context(
                track,
                |track| reads.track_credits(track.clone()),
                unanswered,
                cx,
                |credits: &mut Self, _, answer, cx| {
                    credits.receive(answer, cx);
                    Delivery::Changed
                },
                move |error| on_cancel_error(error),
            );
            let mut credits = Self {
                _reader: reader,
                answer: None,
                open_link,
                open_work,
                theme,
                strings,
                focus: cx.focus_handle(),
                stack: weak_stack,
                details_focus: cx.focus_handle(),
            };
            if let Err(error) = opened {
                credits.receive(Err(error), cx);
            }
            credits
        });
        let request = PopoverRequest {
            anchor,
            placement: PopoverPlacement::Centred,
            width: WIDTH,
            flush: false,
            content: credits.clone().into(),
            focus: credits.read(cx).focus.clone(),
        };
        let Some(id) = stack.update(cx, |stack, cx| stack.open_popover(request, window, cx)) else {
            return;
        };
        let stack = stack.downgrade();
        window
            .subscribe(&credits, cx, move |_, _: &CloseCredits, window, cx| {
                // A released stack's window is gone, with its popovers.
                drop(stack.update(cx, |stack, cx| stack.withdraw(id, window, cx)));
            })
            .detach();
    }

    fn receive(
        &mut self,
        answer: Result<Option<BridgeTrackCredits>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(Some(credits)) => self.answer = Some(Ok(credits)),
            Ok(None) => return cx.emit(CloseCredits),
            Err(error) => match error.display_error(self.strings.read(cx)) {
                Some(error) => self.answer = Some(Err(error)),
                None => return,
            },
        }
        cx.notify();
    }
}

impl GpuiTrackCredits {
    /// The notice's way into the causes behind a failed read.
    fn details(&self, title: SharedString, causes: GpuiErrorDetailsText) -> NoticeDetails {
        let stack = self.stack.clone();
        let strings = self.strings.clone();
        NoticeDetails {
            opening: NoticeOpening::Button,
            focus: self.details_focus.clone(),
            tab_stop: true,
            open: Rc::new(move |window, cx| {
                let alert =
                    error_details_alert(causes.clone(), title.clone(), None, strings.read(cx));
                // A released stack's window is gone, with its popovers.
                drop(stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx)));
            }),
        }
    }
}

impl Render for GpuiTrackCredits {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.clone();
        let content = match &self.answer {
            None => None,
            Some(Ok(credits)) => {
                let face = GpuiTrackCreditsFace {
                    credits,
                    open_link: self.open_link.clone(),
                    open_work: self.open_work.clone(),
                    theme,
                };
                Some(face.element(strings.read(cx), window, cx))
            }
            Some(Err(error)) => {
                let line: SharedString = error.line.clone().into();
                let mut notice = GpuiNotice::new(
                    "track-credits-failure",
                    NoticeHeading::Line(line.clone()),
                    StatusTone::Danger,
                    NoticeLook::Centered(Default::default()),
                );
                // A failure with no causes says all it has in its line.
                notice.details = GpuiErrorDetailsText::from_failure(error, &line)
                    .map(|causes| self.details(line, causes));
                Some(notice.element(theme, strings.read(cx), cx))
            }
        };
        div()
            .id("track-credits")
            .debug_selector(|| "track-credits".into())
            .track_focus(&self.focus)
            .w(WIDTH)
            .children(content)
    }
}
