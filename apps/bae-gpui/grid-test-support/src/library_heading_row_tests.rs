//! The collapsed heading's name and controls share a baseline, and its row holds both.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_grid::{
    GpuiHeadingControls, GpuiHeadingControlsShape, GpuiLibraryHeading, GpuiLibraryViewTitle,
};
use bae_gpui_app_host::component_window::ComponentWindow;
use bae_gpui_bae_kit::theme::{GpuiTheme, ThemeSize, ThemeSpace};
use bae_gpui_bae_kit_views::{control::Control, AnchorBounds};
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{
    div, px, Context, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, TestAppContext, Window, WindowAppearance,
};

/// A collapsed heading over a view whose controls have no checkbox, as the artists' and
/// composers' have none.
pub(crate) struct CollapsedHeading {
    pub(crate) focus: FocusHandle,
}

impl Render for CollapsedHeading {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut collapse = HeaderCollapse::default();
        collapse.update(px(HeaderCollapse::TRACK));
        let controls =
            div().debug_selector(|| "heading-controls".into()).w(px(40.)).h(ThemeSize::HIT_TARGET);
        let heading = GpuiLibraryHeading::Titled {
            back: None,
            title: GpuiLibraryViewTitle {
                control: Control::new(ElementId::from("view"), "Artists", &self.focus),
                anchor: AnchorBounds::default(),
                menu_open: false,
                open_menu: Box::new(|_, _| {}),
            },
            controls: Some(GpuiHeadingControls {
                row: controls.into_any_element(),
                shape: GpuiHeadingControlsShape {
                    height: ThemeSize::HIT_TARGET,
                    holds_checkbox: false,
                },
            }),
            full_width: true,
            collapse: Rc::new(RefCell::new(collapse)),
        };
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(div().w_full().debug_selector(|| "heading".into()).child(heading.element(theme)))
    }
}

#[gpui::test]
async fn the_collapsed_headings_row_grows_to_hold_its_lowered_controls(_cx: &mut TestAppContext) {
    let mut test =
        ComponentWindow::open(|_, cx| CollapsedHeading { focus: cx.focus_handle() }).await;
    let heading = test.input.visual.debug_bounds("heading").unwrap();
    let controls = test.input.visual.debug_bounds("heading-controls").unwrap();
    let below = heading.bottom() - controls.bottom();
    // Layout rounds to whole pixels, so the padding under the controls is off by less than one.
    assert!(
        (below - ThemeSpace::GROUP).abs() < px(1.),
        "the controls reach into the heading's bottom padding, {below} above its edge"
    );
    test.finish();
}
