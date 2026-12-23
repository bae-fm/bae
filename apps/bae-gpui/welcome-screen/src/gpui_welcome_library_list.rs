use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{LibraryStateWords, StatusTone, Title},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeLibrary, BridgeLibraryState,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, ButtonAction, GpuiButton, GpuiRow, RowPress,
    RowPressKind, RowText,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_services::load_error::{LoadAction, LoadError};
use gpui::{div, App, ElementId, Entity, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::{
    failure_notice::{focus_of, FailureNotice},
    WelcomeChoice, WelcomeChoose,
};

/// The libraries on this computer in a box of rows: a click opens one.
#[derive(IntoElement)]
pub struct GpuiWelcomeLibraryList {
    pub libraries: Vec<BridgeLibrary>,
    /// A failed open of one of `libraries`, shown joined under its row.
    pub open_failure: Option<LoadError>,
    /// The library of an unfinished join or restore this computer can't read, which shows after
    /// the libraries.
    pub unreadable_installation: Option<String>,
    /// Whether another library's removal or open runs, which turns the rows off.
    pub disabled: bool,
    pub choose: WelcomeChoose,
    pub stack: Entity<bae_gpui_bae_kit_views::Presentations>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeLibraryList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut rows = Vec::with_capacity(self.libraries.len());
        for library in &self.libraries {
            rows.push(BoxRow::Row(Box::new(self.row(library, window, cx))));
            let failure = self.open_failure.as_ref().filter(|failure| {
                matches!(&failure.step,
                    bae_gpui_services::load_error::LoadStep::Open { library_id }
                        if *library_id == library.id)
            });
            if let Some(failure) = failure {
                if let Some(notice) = self.open_failure_notice(failure, window, cx) {
                    rows.push(BoxRow::JoinedNotice(notice));
                }
            }
        }
        if let Some(library_id) = &self.unreadable_installation {
            rows.push(BoxRow::Row(Box::new(self.unreadable_row(library_id, window, cx))));
        }
        let strings = self.strings.read(cx);
        let heading = text!(strings, Localizable, "Your libraries").into_owned();
        let list = GpuiBox { rows, empty: None }.element(self.theme, strings, window, cx);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .child(
                GpuiThemeTextStyle::STRONG
                    .styled_div(true)
                    .px(ThemeSpace::INLINE)
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(heading, cx)),
            )
            .child(list)
    }
}

impl GpuiWelcomeLibraryList {
    fn row(&self, library: &BridgeLibrary, window: &mut Window, cx: &mut App) -> GpuiRow {
        let strings = self.strings.read(cx);
        let title = library.title(strings).into_owned();
        let line = library.state_line(strings).map(|line| line.into_owned());
        let unreadable = matches!(library.state, BridgeLibraryState::Unreadable { .. });
        let press = library.is_openable().then(|| {
            let id = ElementId::from((ElementId::from("open-library"), library.id.clone()));
            let focus = focus_of(id.clone(), window, cx);
            let (choose, library_id) = (self.choose.clone(), library.id.clone());
            RowPress {
                kind: RowPressKind::Label,
                id,
                focus,
                perform: Rc::new(move |window, cx| {
                    choose(WelcomeChoice::Open(library_id.clone()), window, cx)
                }),
            }
        });
        GpuiRow {
            note: line.map(|line| RowText {
                text: line.into(),
                tone: unreadable.then_some(StatusTone::Danger),
            }),
            strong: true,
            enabled: !self.disabled,
            press,
            ..GpuiRow::new(title)
        }
    }

    fn unreadable_row(&self, library_id: &str, window: &mut Window, cx: &mut App) -> GpuiRow {
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "Unfinished join that cannot be read").into_owned();
        let label = text!(strings, Localizable, "Discard…").into_owned();
        let focus = focus_of("welcome-discard", window, cx);
        let choose = self.choose.clone();
        let discard = GpuiButton::default().element(
            Control::new("welcome-discard", label, &focus).enabled(!self.disabled),
            self.theme,
            ButtonAction::Press,
            move |window, cx| choose(WelcomeChoice::DiscardInstallation, window, cx),
            cx,
        );
        GpuiRow {
            note: Some(RowText { text: library_id.to_owned().into(), tone: None }),
            strong: true,
            enabled: !self.disabled,
            controls: vec![discard],
            ..GpuiRow::new(title)
        }
    }

    fn open_failure_notice(
        &self,
        failure: &LoadError,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::AnyElement> {
        let title = failure.step.title(self.strings.read(cx)).into_owned();
        let retry = (failure.action == Some(LoadAction::Retry)).then(|| {
            let (choose, failure) = (self.choose.clone(), failure.clone());
            let press: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |window, cx| {
                choose(WelcomeChoice::Retry(failure.clone()), window, cx)
            });
            ("retry-library", press)
        });
        FailureNotice {
            id: "library",
            title: Some(title.into()),
            advice: None,
            error: &failure.error,
            retry,
        }
        .element(&self.stack, self.theme, &self.strings, window, cx)
    }
}
