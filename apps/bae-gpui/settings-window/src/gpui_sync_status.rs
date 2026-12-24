//! The top of the Sync page: the state sync is in, why, what to do and when it last finished.

use std::time::SystemTime;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeCountdown,
};
use bae_gpui_bae_kit_views::{
    shot_elements::labelled_text, view_work_counter::ViewWorkCounter, CountdownTimeline, GpuiRow,
    RowText, RowValue,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, StyleRefinement, Styled, Window,
};

/// The state in words and its color, then its cause with any countdown under it, its fix and when
/// sync last finished, each only when there is one.
pub struct GpuiSyncStatus {
    pub status: SharedString,
    pub tone: Option<StatusTone>,
    pub cause: Option<SharedString>,
    /// The line under the cause that counts down to when sync goes on.
    pub countdown: Option<AnyElement>,
    /// The fix's button, with what its press runs.
    pub fix: Option<AnyElement>,
    pub last_synced: Option<SharedString>,
}

impl GpuiSyncStatus {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let mut status = GpuiRow::new(text!(strings, Localizable, "Status").into_owned());
        status.value = Some(RowValue::Line(RowText { text: self.status, tone: self.tone }));
        status.explained = self.cause.is_some() || self.fix.is_some();
        let mut rows = vec![BoxRow::Row(Box::new(status))];
        let countdown = self.countdown;
        let cause = self.cause.map(|cause| {
            let line =
                labelled_text("sync-cause", cause, GpuiThemeTextStyle::DETAIL.styled_div(true), cx);
            div()
                .flex()
                .flex_col()
                .gap(ThemeSpace::INLINE)
                .child(line)
                .children(countdown)
                .into_any_element()
        });
        let parts: Vec<_> = [cause, self.fix].into_iter().flatten().collect();
        if !parts.is_empty() {
            let explanation = div()
                .w_full()
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
                .px(ThemeSpace::GROUP)
                .pb(ThemeSpace::RELATED + ThemeSpace::LINE)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .children(parts);
            rows.push(BoxRow::Explanation(explanation.into_any_element()));
        }
        if let Some(last_synced) = self.last_synced {
            let mut row = GpuiRow::new(text!(strings, Localizable, "Last synced").into_owned());
            row.value = Some(last_synced.into());
            rows.push(BoxRow::Row(Box::new(row)));
        }
        GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element()
    }
}

/// The countdown under a sync state's cause, which renders alone as its seconds change.
pub struct SyncCountdown {
    timeline: Entity<CountdownTimeline>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl SyncCountdown {
    pub fn new(
        countdown: BridgeCountdown,
        now: SystemTime,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut App,
    ) -> Entity<Self> {
        let timeline = cx.new(|cx| CountdownTimeline::new(countdown, now, cx));
        cx.new(|cx| {
            cx.observe(&timeline, |_, _, cx| cx.notify()).detach();
            cx.observe(&strings, |_, _, cx| cx.notify()).detach();
            cx.observe(&theme, |_, _, cx| cx.notify()).detach();
            Self { timeline, strings, theme }
        })
    }

    /// The line as the view's one line of detail text, which is drawn again only for itself.
    pub fn element(countdown: &Entity<Self>) -> AnyElement {
        let line = GpuiThemeTextStyle::DETAIL.line_height.expect("detail has a line height");
        AnyView::from(countdown.clone())
            .cached(StyleRefinement::default().w_full().h(line))
            .into_any_element()
    }
}

impl Render for SyncCountdown {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let line = self.timeline.read(cx).line(self.strings.read(cx));
        let style = GpuiThemeTextStyle::DETAIL;
        let view = style
            .styled_div(true)
            .font(style.tabular_font())
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY));
        labelled_text("sync-countdown", line.into(), view, cx)
    }
}
