use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use gpui::{px, AnyElement, App, Entity, IntoElement, RenderOnce, Window};

/// The sheet that asks for the S3 key a restore needs when its code holds none.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeAddCodeS3Key {
    /// The key's two fields, under what went wrong.
    pub fields: AnyElement,
    pub can_add: bool,
    /// Whether an alert covers the sheet.
    pub covered: bool,
    pub cancel: WindowAction,
    pub add: WindowAction,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeAddCodeS3Key {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "S3 key").into_owned();
        let message =
            text!(strings, Localizable, "Enter your credentials for your S3 storage.").into_owned();
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let add_label = text!(strings, Localizable, "Add").into_owned();
        let cancel_focus = kept_focus("welcome-s3-cancel", window, cx);
        let add_focus = kept_focus("welcome-s3-add", window, cx);
        let (cancel, add) = (self.cancel, self.add);
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("welcome-s3-cancel", cancel_label, &cancel_focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let add = GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
            .element(
                Control::new("welcome-s3-add", add_label, &add_focus).enabled(self.can_add),
                theme,
                ButtonAction::Default,
                move |window, cx| add(window, cx),
                cx,
            );
        GpuiSheet {
            width: px(440.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: title.into(),
                message: Some(message.into()),
            })),
            content: self.fields,
            footer: Some(
                GpuiSheetFooter { leading: Vec::new(), trailing: vec![cancel, add] }
                    .into_any_element(),
            ),
            theme,
            dimmed: self.covered,
        }
    }
}
