use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeError, BridgeLibrary,
};
use bae_gpui_bae_kit_services::AppProblem;
use bae_gpui_bae_kit_views::{shot_elements::shot_text, Logo, Presentations, WindowAction};
use bae_gpui_components::GpuiProgressContainer;
use bae_gpui_services::load_error::{LoadAction, LoadError, LoadStep};
use gpui::{
    div, px, AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderOnce, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    failure_notice::FailureNotice, GpuiWelcomeActions, GpuiWelcomeLibraryList, WelcomeChoice,
    WelcomeChoose,
};

/// The width of the column the notices and libraries share.
const COLUMN_WIDTH: Pixels = px(420.);

/// The computer's libraries as the welcome screen has read them.
pub enum HomeListing {
    Loading,
    Failed(BridgeError),
    Listed(Vec<BridgeLibrary>),
}

/// A removal that left files on this computer, and why.
pub struct UnfinishedRemovalShown {
    pub error: BridgeError,
    /// Whether deleting the files is still to be done.
    pub files_remain: bool,
    /// The steps of finishing it, while that runs.
    pub finishing: Option<AnyElement>,
}

/// The first screen: open a library on this computer, or create one.
#[derive(IntoElement)]
pub struct GpuiWelcomeHome {
    pub listing: HomeListing,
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
    pub choose: WelcomeChoose,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeHome {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let libraries = match &self.listing {
            HomeListing::Listed(libraries) => libraries.as_slice(),
            HomeListing::Loading | HomeListing::Failed(_) => &[],
        };
        // The buttons stand on their own when the listing read no libraries or failed; once it
        // lists some they are the list's, and nothing shows while it loads.
        let first_run = match &self.listing {
            HomeListing::Loading => false,
            HomeListing::Failed(_) => true,
            HomeListing::Listed(libraries) => {
                libraries.is_empty() && self.unreadable_installation.is_none()
            }
        };
        // A failed open shows under its library's row once the list holds that library.
        let in_list = matches!(
            &self.load_error,
            Some(LoadError { step: LoadStep::Open { library_id }, .. })
                if libraries.iter().any(|library| library.id == *library_id)
        );
        let load_error = if in_list { None } else { self.load_error.take() };
        let tagline =
            text!(self.strings.read(cx), Localizable, "Your music, everywhere").into_owned();
        let side = if first_run { px(120.) } else { px(72.) };
        let logo = Logo { side, bob: true, glow: true, theme: self.theme }.element(
            "welcome-logo".into(),
            window,
            cx,
        );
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
                    .child(shot_text(tagline, cx)),
            );
        let mut column = Vec::new();
        column.extend(self.launch_problem_notice(window, cx));
        column.extend(self.setup_error_notice(window, cx));
        column.extend(load_error.and_then(|error| self.load_error_notice(&error, window, cx)));
        column.extend(
            self.unfinished
                .take()
                .and_then(|unfinished| self.unfinished_notice(unfinished, window, cx)),
        );
        match self.listing {
            HomeListing::Loading => {}
            // The load error states the failed read where the launch's read failed.
            HomeListing::Failed(error) => {
                let stated =
                    matches!(&self.load_error, Some(LoadError { step: LoadStep::List, .. }));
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
            HomeListing::Listed(libraries) => {
                if !libraries.is_empty() || self.unreadable_installation.is_some() {
                    column.push(
                        GpuiWelcomeLibraryList {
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
            .gap(ThemeSpace::PAGE + ThemeSpace::RELATED)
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
            title: Some(problem.title.as_str().into()),
            advice: problem.advice.clone(),
            error: &problem.error,
            retry: None,
        }
        .element(&self.stack, self.theme, &self.strings, window, cx)
    }

    fn setup_error_notice(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        FailureNotice {
            id: "unfinished-setup",
            title: None,
            advice: None,
            error: self.setup_error.as_ref()?,
            retry: None,
        }
        .element(&self.stack, self.theme, &self.strings, window, cx)
    }

    fn load_error_notice(
        &self,
        failure: &LoadError,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let title = failure.step.title(self.strings.read(cx)).into_owned();
        let retry = (failure.action == Some(LoadAction::Retry)).then(|| {
            let (choose, failure) = (self.choose.clone(), failure.clone());
            let press: WindowAction = Rc::new(move |window, cx| {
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

    fn unfinished_notice(
        &self,
        unfinished: UnfinishedRemovalShown,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let title = text!(self.strings.read(cx), Core, "ui.load_error.removal.title").into_owned();
        // While finishing runs, its steps show and Retry waits.
        let retry = (unfinished.files_remain && unfinished.finishing.is_none()).then(|| {
            let choose = self.choose.clone();
            let press: WindowAction =
                Rc::new(move |window, cx| choose(WelcomeChoice::FinishRemoval, window, cx));
            ("retry-removal", press)
        });
        let notice = FailureNotice {
            id: "removal",
            title: Some(title.into()),
            advice: None,
            error: &unfinished.error,
            retry,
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
        title: Some(title.into()),
        advice: None,
        error,
        retry: Some(("retry-listing", press)),
    }
    .element(stack, theme, strings, window, cx)
}
