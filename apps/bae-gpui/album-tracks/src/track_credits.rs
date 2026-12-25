//! A track's Credits, the popover its menu's Credits entry opens.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, DisplayError, NameSentence},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork, BridgeError, BridgeTrackCredits,
};
use bae_gpui_bae_kit_services::{AlbumDetailsReads, DetailReader};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_bae_kit_views::{
    shot_elements::shown_text, view_work_counter::ViewWorkCounter, GpuiDivider, GpuiPopover,
    NoticeDetails, PopoverPlacement, PopoverRequest, Presentations,
};
use bae_gpui_components::GpuiLinkText;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, AppContext, Bounds, Context, ElementId,
    Entity, EventEmitter, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, Role, SharedString, StatefulInteractiveElement, Styled, WeakEntity, Window,
};

use crate::{
    close_then_open, credit_section::at_start, read_failure, receive_followed, CloseCredits,
    CreditsParts, GpuiCreditSection, GpuiPeopleText, OpenLink,
};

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
        let direction = TextDirection::translated(strings);
        let head = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(at_start(
                direction,
                GpuiThemeTextStyle::HEADING.styled_div(true),
                shown_text(self.credits.title.clone(), cx),
            ))
            .child(at_start(direction, div().text_color(secondary), shown_text(number, cx)));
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
        let rows = match section {
            BridgeCreditsSection::Musicians { credits }
            | BridgeCreditsSection::Production { credits }
            | BridgeCreditsSection::Other { credits } => {
                self.credit_rows(index, credits, strings, window, cx)
            }
            BridgeCreditsSection::Works { works, .. } => works
                .iter()
                .enumerate()
                .map(|(row, work)| self.work_row(index, row, work, strings, window))
                .collect(),
        };
        GpuiCreditSection {
            id: ElementId::NamedInteger("track-credits-section".into(), index as u64),
            title: GpuiCreditSection::heading(section, strings),
            rows,
            direction: TextDirection::translated(strings),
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
        let direction = TextDirection::translated(strings);
        credits
            .iter()
            .enumerate()
            .map(|(row, credit)| {
                let id: SharedString = format!("track-credit-{section}-{row}").into();
                let names = GpuiPeopleText {
                    id: id.clone(),
                    sentence: NameSentence::people(&credit.people, None, strings),
                    tint: None,
                    one_line: false,
                    direction,
                    theme: self.theme,
                    open: self.open_link.clone(),
                };
                let role = shown_text(credit.role.text(strings), cx);
                self.row(id, 0, names.into_any_element(), role, direction, window)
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
        let direction = TextDirection::translated(strings);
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
                tint: None,
                one_line: false,
                direction,
                theme: self.theme,
                open: self.open_link.clone(),
            })
        });
        self.row(
            id,
            work.depth,
            title.into_any_element(),
            composers.into_any_element(),
            direction,
            window,
        )
    }

    /// One row under a hairline: the name, then the role beside it.
    fn row(
        &self,
        id: SharedString,
        depth: u32,
        name: AnyElement,
        role: AnyElement,
        direction: TextDirection,
        window: &Window,
    ) -> AnyElement {
        // A part stands in from the work it belongs to.
        let name_column = direction.pad(
            div().flex_none().w(NAME_COLUMN),
            ThemeSpace::EDGE * depth as f32,
            px(0.),
        );
        let role_column =
            div().flex_1().min_w_0().text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY));
        div()
            .id(ElementId::Name(id))
            .role(Role::Group)
            .flex()
            .flex_col()
            .child(GpuiDivider::horizontal().element(self.theme, window))
            .child(
                direction
                    .row(div())
                    .items_start()
                    .gap(ThemeSpace::GROUP)
                    .py(ThemeSpace::COMPACT)
                    .child(at_start(direction, name_column, name))
                    .child(at_start(direction, role_column, role)),
            )
            .into_any_element()
    }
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
        parts: CreditsParts,
        unanswered: &UnansweredCount,
        window: &mut Window,
        cx: &mut App,
    ) {
        let CreditsParts { stack, theme, strings, open_link, open_work, on_cancel_error } = parts;
        let weak_stack = stack.downgrade();
        let credits = cx.new(|cx: &mut Context<Self>| {
            // A press on a name or a work closes the popover before it opens
            // the page.
            let (open_link, open_work) = close_then_open(open_link, open_work, cx);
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
        receive_followed(&mut self.answer, answer, &self.strings, cx);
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
                let causes = NoticeDetails::alert(
                    self.stack.clone(),
                    self.strings.clone(),
                    self.details_focus.clone(),
                    error,
                );
                let notice = read_failure("track-credits-failure", error, causes);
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
