//! The sheet that says a device or a person joins only through a cloud home.

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, EntitySheet, GpuiButton, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use gpui::{
    px, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, Render, Window,
};

/// What the person asked for, which needs a cloud home first.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoCloudHomeReason {
    AddDevice,
    Invite,
}

/// Asks the person who wants to add a device or invite someone to set up a cloud home first:
/// *Cancel*, or *Set up a cloud home…*, which opens the setup.
pub struct GpuiLibraryAvatarMenuNoCloudHome {
    reason: NoCloudHomeReason,
    set_up: WindowAction,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    presented: Option<EntitySheet>,
    cancel_focus: FocusHandle,
    set_up_focus: FocusHandle,
}

impl GpuiLibraryAvatarMenuNoCloudHome {
    /// Show the question over the window of `stack`. `set_up` opens the setup.
    pub fn open(
        reason: NoCloudHomeReason,
        set_up: WindowAction,
        stack: &Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let sheet = cx.new(|cx: &mut Context<Self>| Self {
            reason,
            set_up,
            theme,
            strings,
            presented: None,
            cancel_focus: cx.focus_handle().tab_stop(true),
            set_up_focus: cx.focus_handle().tab_stop(true),
        });
        let focus = sheet.read(cx).set_up_focus.clone();
        let presented =
            EntitySheet::open(stack, &sheet, focus, Self::face, Self::close, window, cx);
        sheet.update(cx, |sheet, _| sheet.presented = Some(presented));
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = &self.presented {
            presented.withdraw(window, cx);
        }
    }

    fn set_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        (self.set_up)(window, cx);
    }

    /// The sheet's frame and words, with the buttons the sheet draws as a view.
    fn face(&self, sheet: &Entity<Self>, _: &WindowAction, covered: bool, cx: &App) -> AnyElement {
        let strings = self.strings.read(cx);
        let (title, message) = match self.reason {
            NoCloudHomeReason::AddDevice => (
                text!(strings, Localizable, "Add a device"),
                text!(strings, Core, "ui.gpui.no_cloud_home.add_device"),
            ),
            NoCloudHomeReason::Invite => (
                text!(strings, Localizable, "Invite someone"),
                text!(strings, Core, "ui.gpui.no_cloud_home.invite"),
            ),
        };
        GpuiSheet {
            width: px(420.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: title.into_owned().into(),
                message: Some(message.into_owned().into()),
            })),
            content: sheet.clone().into_any_element(),
            footer: None,
            theme: self.theme.read(cx).theme(),
            dimmed: covered,
        }
        .into_any_element()
    }
}

impl Render for GpuiLibraryAvatarMenuNoCloudHome {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let set_up_label = text!(strings, Localizable, "Set up a cloud home…").into_owned();
        let sheet = cx.weak_entity();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("no-cloud-home-cancel", cancel_label, &self.cancel_focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // A released sheet has closed.
                        sheet.update_unless_released(cx, |sheet, cx| sheet.close(window, cx));
                    },
                    cx,
                );
        let sheet = cx.weak_entity();
        let set_up =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("no-cloud-home-set-up", set_up_label, &self.set_up_focus),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| {
                        sheet.update_unless_released(cx, |sheet, cx| sheet.set_up(window, cx));
                    },
                    cx,
                );
        GpuiSheetFooter {
            leading: Vec::new(),
            trailing: vec![cancel.into_any_element(), set_up.into_any_element()],
        }
    }
}
