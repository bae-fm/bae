use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeError, BridgeLibraryListing,
};
use bae_gpui_bae_kit_services::{AppProblem, LibraryListing};
use bae_gpui_bae_kit_views::{
    shot_elements::shown_text, NoticeLook, NoticeRow, Presentations, WindowAction,
};
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::load_error::{LoadError, LoadStep};
use gpui::{
    div, px, AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    failure_notice::{load_error_notice, FailureButton, FailureNotice, FailureTitle, UnderTitle},
    GpuiWelcomeActions, GpuiWelcomeLibraryList, WelcomeChoice, WelcomeChoose,
};

/// The width of the column the notices and libraries share.
pub(crate) const COLUMN_WIDTH: Pixels = px(420.);

/// The element that stands for the logo at the width the screen gives it.
type LogoElement = Rc<dyn Fn(Pixels, &mut App) -> AnyElement>;

/// A removal that left files on this computer, and why.
pub struct UnfinishedRemovalShown {
    pub error: BridgeError,
    /// Whether core says finishing the removal again can succeed.
    pub can_retry: bool,
    /// The steps of finishing it, while that runs.
    pub finishing: Option<AnyElement>,
}

/// The first screen: open a library on this computer, or create one.
#[derive(IntoElement)]
pub struct GpuiWelcomeHome {
    pub logo: LogoElement,
    pub listing: LibraryListing,
    /// What launch found wrong, shown above `load_error` and never replaced by it.
    pub launch_problem: Option<AppProblem>,
    /// A failed step the app ran for a library.
    pub load_error: Option<LoadError>,
    /// Why what this computer has under way could not be read or discarded.
    pub setup_error: Option<BridgeError>,
    /// The library of an unfinished join or restore this computer can't read.
    pub unreadable_installation: Option<String>,
    pub unfinished: Option<UnfinishedRemovalShown>,
    /// The library whose removal or its count runs, and the step it is on.
    pub running: Option<(String, Entity<GpuiProgressContainer>)>,
    /// Whether a removal runs, which turns the screen's controls off.
    pub busy: bool,
    /// The library open under the screen's sheet, which the list offers no removal of.
    pub open_library: Option<String>,
    pub choose: WelcomeChoose,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeHome {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The buttons stand on their own when the listing read no libraries or failed; once it
        // lists some they are the list's, and nothing shows while it loads.
        let first_run = match &self.listing {
            LibraryListing::Loading => false,
            LibraryListing::Failed(_) => true,
            LibraryListing::Listed(answer) => {
                !answer.listing.has_libraries && self.unreadable_installation.is_none()
            }
        };
        let failed_open = self.load_error.as_ref().and_then(LoadError::failed_open);
        // Only the listing says whether a failed open's library has a row, so until one answers
        // for it the failure shows nowhere. A listing that failed has no rows.
        let (in_list, unplaced) = match (&self.listing, failed_open) {
            (_, None) | (LibraryListing::Failed(_), _) => (false, false),
            (LibraryListing::Listed(answer), Some(failed)) => match &answer.asked {
                Some(asked) if asked.id == failed => (asked.listed, false),
                Some(_) | None => (false, true),
            },
            (LibraryListing::Loading, Some(_)) => (false, true),
        };
        // The load error states the failed read where the launch's read failed.
        let stated = matches!(&self.load_error, Some(LoadError { step: LoadStep::List, .. }));
        let load_error = if in_list || unplaced { None } else { self.load_error.take() };
        let tagline =
            text!(self.strings.read(cx), Localizable, "Your music, everywhere").into_owned();
        let side = if first_run { px(120.) } else { px(72.) };
        let logo = (self.logo)(side, cx);
        let header = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(if first_run { ThemeSpace::GROUP } else { ThemeSpace::RELATED + ThemeSpace::LINE })
            .child(logo)
            .child(
                GpuiThemeTextStyle::HEADING
                    .styled_div(true)
                    .font_weight(gpui::FontWeight::NORMAL)
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(tagline, cx)),
            );
        let mut column = Vec::new();
        column.extend(self.launch_problem_notice(window, cx));
        column.extend(self.setup_error_notice(window, cx));
        column.extend(load_error.and_then(|error| {
            load_error_notice(
                &error,
                NoticeLook::Filled(NoticeRow::default()),
                &self.choose,
                &self.stack,
                self.theme,
                &self.strings,
                window,
                cx,
            )
        }));
        column.extend(
            self.unfinished
                .take()
                .and_then(|unfinished| self.unfinished_notice(unfinished, window, cx)),
        );
        match self.listing {
            LibraryListing::Loading => {}
            LibraryListing::Failed(error) => {
                if !stated {
                    column.extend(listing_failure(
                        &error,
                        &self.choose,
                        &self.stack,
                        self.theme,
                        &self.strings,
                        window,
                        cx,
                    ));
                }
            }
            LibraryListing::Listed(answer) => {
                let BridgeLibraryListing { libraries, has_libraries, .. } = answer.listing;
                if has_libraries || self.unreadable_installation.is_some() {
                    column.push(
                        GpuiWelcomeLibraryList {
                            open_library: self.open_library.clone(),
                            libraries,
                            open_failure: self.load_error.filter(|_| in_list),
                            unreadable_installation: self.unreadable_installation,
                            running: self.running,
                            disabled: self.busy,
                            choose: self.choose.clone(),
                            stack: self.stack.clone(),
                            theme: self.theme,
                            strings: self.strings.clone(),
                        }
                        .into_any_element(),
                    );
                }
            }
        }
        let top = if first_run { px(0.) } else { ThemeSpace::SECTION + ThemeSpace::INLINE };
        let bottom =
            ThemeSpace::PAGE + if first_run { ThemeSpace::INLINE } else { ThemeSpace::EDGE };
        let content = div()
            .min_h_full()
            .w_full()
            .px(ThemeSpace::EDGE)
            .pt(top)
            .pb(bottom)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(if first_run {
                ThemeSpace::PAGE + ThemeSpace::RELATED
            } else {
                ThemeSpace::SECTION + ThemeSpace::INLINE
            })
            .child(header)
            .children((!column.is_empty()).then(|| {
                div()
                    .w_full()
                    .max_w(COLUMN_WIDTH)
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::RELATED)
                    .children(column)
            }))
            .children(first_run.then(|| GpuiWelcomeActions {
                disabled: self.busy,
                choose: self.choose,
                theme: self.theme,
                strings: self.strings,
            }));
        div().id("welcome-home").size_full().overflow_y_scroll().child(content)
    }
}

impl GpuiWelcomeHome {
    fn launch_problem_notice(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let problem = self.launch_problem.as_ref()?;
        FailureNotice {
            id: "sign-in-settings",
            title: Some(FailureTitle {
                words: problem.title.as_str().into(),
                under: problem.advice.clone().map_or(UnderTitle::ErrorLine, UnderTitle::Advice),
            }),
            error: &problem.error,
            button: None,
            look: NoticeLook::Filled(NoticeRow::default()),
        }
        .element(&self.stack, self.theme, &self.strings, window, cx)
    }

    fn setup_error_notice(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        FailureNotice {
            id: "unfinished-setup",
            title: None,
            error: self.setup_error.as_ref()?,
            button: None,
            look: NoticeLook::Filled(NoticeRow::default()),
        }
        .element(&self.stack, self.theme, &self.strings, window, cx)
    }

    fn unfinished_notice(
        &self,
        unfinished: UnfinishedRemovalShown,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let title = text!(self.strings.read(cx), Core, "ui.load_error.removal.title").into_owned();
        // While a removal or a finishing runs, no finishing starts, so Retry is off. A
        // finishing shows its steps.
        let retry = unfinished.can_retry.then(|| {
            let label = text!(self.strings.read(cx), Localizable, "Retry").into_owned();
            if self.busy {
                return FailureButton::Off("retry-removal", label);
            }
            let choose = self.choose.clone();
            let press: WindowAction =
                Rc::new(move |window, cx| choose(WelcomeChoice::FinishRemoval, window, cx));
            FailureButton::Offer("retry-removal", label, press)
        });
        let notice = FailureNotice {
            id: "removal",
            title: Some(FailureTitle { words: title.into(), under: UnderTitle::ErrorLine }),
            error: &unfinished.error,
            button: retry,
            look: NoticeLook::Filled(NoticeRow::default()),
        }
        .element(&self.stack, self.theme, &self.strings, window, cx)?;
        Some(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED)
                .child(notice)
                .children(unfinished.finishing)
                .into_any_element(),
        )
    }
}

/// Why the computer's libraries could not be read, with Retry.
fn listing_failure(
    error: &BridgeError,
    choose: &WelcomeChoose,
    stack: &Entity<Presentations>,
    theme: GpuiTheme,
    strings: &Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let title = LoadStep::List.title(strings.read(cx)).into_owned();
    let choose = choose.clone();
    let press: WindowAction =
        Rc::new(move |window, cx| choose(WelcomeChoice::RetryListing, window, cx));
    FailureNotice {
        id: "library-list",
        title: Some(FailureTitle { words: title.into(), under: UnderTitle::ErrorLine }),
        error,
        button: Some(FailureButton::Retry("retry-listing", press)),
        look: NoticeLook::Filled(NoticeRow::default()),
    }
    .element(stack, theme, strings, window, cx)
}
