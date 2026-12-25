//! The pop-up that chooses the format of a save.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    diagnostics::warn_save_formats, strings::Strings, text, theme::GpuiWindowTheme, BridgeError,
    BridgeSaveChoiceRow, BridgeSavePreset,
};
use bae_gpui_bae_kit_store::{Delivery, ScreenSubscription, UnansweredCount};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, GpuiMenuItem, GpuiPopUpButton, MenuEntry,
    MenuLines, Presentations, WindowAction, POP_UP_HEIGHT,
};
use bae_gpui_services::outputs::{AddedSavePreset, OutputCalls, Outputs};
use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Empty, Entity, FocusHandle, IntoElement, Render,
    SharedString, StyleRefinement, Styled, Subscription, WeakEntity, Window,
};

use crate::save_panel_format::FORMAT_POP_UP_WIDTH;

/// Where a pop-up sends why its read of the formats failed.
pub type FormatsFailed = Rc<dyn Fn(BridgeError, &mut App)>;

/// The formats by name, then a line and *Edit formats…*, over one live read of
/// them. The read marks chosen the format picked here, or added in Settings
/// since, while a row holds it, else the format the last save used. Dropping
/// the picker ends the read.
pub struct SaveFormatPicker {
    formats: Vec<BridgeSavePreset>,
    chosen: usize,
    select: Box<dyn Fn(String) -> Result<(), BridgeError>>,
    read: ScreenSubscription,
    unanswered: UnansweredCount,
    failed: FormatsFailed,
    open_formats: WindowAction,
    /// Weak, because the stack holds the sheet that holds this picker.
    stack: WeakEntity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    focus: FocusHandle,
    _subscriptions: [Subscription; 4],
}

/// What a picker is made of. `last_used` is what it shows until the read
/// answers, and `open_formats` opens the settings that edit the formats.
pub struct SaveFormatPickerParts {
    pub last_used: BridgeSavePreset,
    pub open_formats: WindowAction,
    pub failed: FormatsFailed,
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

impl SaveFormatPicker {
    pub fn new<C: OutputCalls>(
        outputs: &Entity<Outputs<C>>,
        parts: SaveFormatPickerParts,
        unanswered: UnansweredCount,
        cx: &mut App,
    ) -> Entity<Self> {
        let choice = outputs.read(cx).subscribe_save_choice(parts.last_used.id.clone());
        cx.new(|cx| {
            let mut read = ScreenSubscription::default();
            read.start_with_context(
                choice.values,
                &unanswered,
                cx,
                |picker: &mut Self, answer, cx| match answer {
                    Ok(rows) => {
                        picker.show(rows);
                        Delivery::Changed
                    }
                    Err(error) => {
                        (picker.failed)(error, cx);
                        Delivery::Unchanged
                    }
                },
                |_| {},
                |error| warn_save_formats(&format!("Cancel a read of the formats: {error:?}")),
            );
            let added = cx.subscribe(outputs, |picker: &mut Self, _, added, cx| {
                let AddedSavePreset(id) = added;
                picker.select(id.clone(), cx);
            });
            let language = cx.observe(&parts.strings, |_, _, cx| cx.notify());
            let appearance = cx.observe(&parts.theme, |_, _, cx| cx.notify());
            // The stack states whether this pop-up's menu is open.
            let menu = cx.observe(&parts.stack, |_, _, cx| cx.notify());
            Self {
                formats: vec![parts.last_used],
                chosen: 0,
                select: choice.select,
                read,
                unanswered,
                failed: parts.failed,
                open_formats: parts.open_formats,
                stack: parts.stack.downgrade(),
                theme: parts.theme,
                strings: parts.strings,
                focus: cx.focus_handle(),
                _subscriptions: [added, language, appearance, menu],
            }
        })
    }

    /// The format the pop-up shows, which a save writes.
    pub fn chosen(&self) -> &BridgeSavePreset {
        &self.formats[self.chosen]
    }

    /// The pop-up in its place, where it renders again only when what it
    /// shows changes.
    pub fn embed(picker: &Entity<Self>) -> AnyElement {
        let size = StyleRefinement::default().w(FORMAT_POP_UP_WIDTH).h(POP_UP_HEIGHT);
        AnyView::from(picker.clone()).cached(size).into_any_element()
    }

    fn show(&mut self, rows: Vec<BridgeSaveChoiceRow>) {
        self.chosen =
            rows.iter().position(|row| row.chosen).expect("the read marks one format chosen");
        self.formats = rows.into_iter().map(|row| row.preset).collect();
    }

    /// Ask the read to mark the format `id`.
    fn select(&mut self, id: String, cx: &mut Context<Self>) {
        match (self.select)(id) {
            Ok(()) => self.read.expect_answer(&self.unanswered),
            Err(error) => (self.failed)(error, cx),
        }
    }

    fn lines(&self, cx: &mut Context<Self>) -> MenuLines {
        let edit: SharedString =
            text!(self.strings.read(cx), Localizable, "Edit formats…").into_owned().into();
        let formats = self.formats.clone();
        let chosen = self.chosen;
        let picker = cx.weak_entity();
        let open_formats = self.open_formats.clone();
        Rc::new(move |_| {
            let open_formats = open_formats.clone();
            let choices = formats.iter().enumerate().map(|(index, format)| {
                let (picker, id) = (picker.clone(), format.id.clone());
                let item = GpuiMenuItem::new(format.name.clone(), move |_, cx| {
                    // A closed sheet has no choice to move.
                    picker.update_unless_released(cx, |picker, cx| picker.select(id.clone(), cx));
                });
                MenuEntry::Item(item.checked(index == chosen))
            });
            let edit = GpuiMenuItem::new(edit.clone(), move |window, cx| open_formats(window, cx));
            choices.chain([MenuEntry::Divider, MenuEntry::Item(edit)]).collect()
        })
    }
}

impl Render for SaveFormatPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let label = text!(self.strings.read(cx), Localizable, "Format").into_owned();
        // The stack draws this picker, so a released one draws nothing.
        let Some(stack) = self.stack.upgrade() else { return Empty.into_any_element() };
        GpuiPopUpButton {
            control: Control::new("save-format", label, &self.focus),
            value: self.chosen().name.clone().into(),
            entries: self.lines(cx),
            native: true,
            width: Some(FORMAT_POP_UP_WIDTH),
            stack,
            theme: self.theme.read(cx).theme(),
        }
        .into_any_element()
    }
}
