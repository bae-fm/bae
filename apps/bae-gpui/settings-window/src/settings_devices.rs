//! Your devices: the devices of this person that can open the library, and the ones removed.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, Label, LocalizedFailure},
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeActiveDevice, BridgeFormerDevice, BridgeMember,
};
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle, MembershipStore};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, shot_elements::shot_text,
    view_work_counter::ViewWorkCounter, AlertButtonRole, AlertRequest, ButtonAction,
    FailedReadNotice, FailureNotice, GpuiButton, GpuiMenuItem, GpuiRow, GpuiSection, MenuEntry,
    NoticeLook, RowText,
};
use bae_gpui_components::{
    BoxRow, GpuiBox, GpuiDisclosure, GpuiMoreMenu, GpuiSheetFooter, MoreMenuLook,
};
use gpui::{
    div, AnyElement, App, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window,
};

use crate::{
    device_change::DeviceChange, pane_column::pane_column,
    settings_add_device::GpuiSettingsAddDevice, settings_pane_parts::SettingsPaneParts,
};

pub struct GpuiSettingsDevices<H: LibrarySessionHandle> {
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    membership: Entity<MembershipStore<H::MembershipReads>>,
    /// Whether a removal or a confirmation that this page asked for runs.
    changing: bool,
    /// Why the last one failed.
    failure: Option<DisplayError>,
    /// Whether the list of removed devices is open.
    removed_open: bool,
    add: FocusHandle,
    removed: FocusHandle,
    removed_group: FocusHandle,
    details: FocusHandle,
    _subscriptions: [Subscription; 4],
}

impl<H: LibrarySessionHandle + LibraryCalls> GpuiSettingsDevices<H> {
    pub fn new(
        parts: SettingsPaneParts,
        membership: Entity<MembershipStore<H::MembershipReads>>,
        library: Rc<Library<H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let (people, read_error) = {
            let membership = membership.read(cx);
            (membership.people().clone(), membership.people_error().clone())
        };
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&people, |_, _, cx| cx.notify()),
            cx.observe(&read_error, |_, _, cx| cx.notify()),
        ];
        Self {
            parts,
            library,
            membership,
            changing: false,
            failure: None,
            removed_open: false,
            add: cx.focus_handle(),
            removed: cx.focus_handle(),
            removed_group: cx.focus_handle(),
            details: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// A removal or a confirmation that this page asked for has started.
    pub(crate) fn change_started(&mut self, cx: &mut Context<Self>) {
        self.changing = true;
        self.failure = None;
        cx.notify();
    }

    pub(crate) fn change_ended(&mut self, failure: Option<DisplayError>, cx: &mut Context<Self>) {
        self.changing = false;
        self.failure = failure;
        cx.notify();
    }

    fn set_removed_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.removed_open = open;
        cx.notify();
    }

    fn ask_to_remove(
        &mut self,
        device: u64,
        name: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Remove %@?", &*name).into_owned().into();
        let message =
            text!(strings, Localizable, "The device loses access to the library.").into_owned();
        let remove = text!(strings, Localizable, "Remove").into_owned().into();
        let change = DeviceChange::new(cx.weak_entity(), self.library.clone(), &self.parts);
        let request = AlertRequest::confirmation(
            title,
            message.into(),
            remove,
            AlertButtonRole::Destructive,
            strings,
            Rc::new(move |window, cx| {
                change.clone().remove(device, window.window_handle().window_id(), cx);
            }),
        );
        self.parts.presentations.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }

    fn add_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        GpuiSettingsAddDevice::open(
            self.library.sync(),
            self.membership.clone(),
            self.parts.clone(),
            self.library.reporter().clone(),
            window,
            cx,
        );
    }

    /// The devices that can open the library, this one first, with Add device… under them.
    fn devices_section(
        &self,
        devices: &[BridgeActiveDevice],
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let rows: Vec<BoxRow> = devices
            .iter()
            .map(|device| BoxRow::Row(Box::new(self.device_row(device, theme, window, cx))))
            .collect();
        let label = text!(self.parts.strings.read(cx), Localizable, "Add device…").into_owned();
        let page = cx.weak_entity();
        let add = GpuiButton::default().element(
            Control::new("devices-add", label, &self.add),
            theme,
            ButtonAction::Press,
            move |window, cx| {
                // A released page has closed.
                drop(page.update(cx, |page, cx| page.add_device(window, cx)));
            },
            cx,
        );
        let footer =
            GpuiSheetFooter { leading: Vec::new(), trailing: vec![add.into_any_element()] };
        let content = GpuiBox { rows, empty: None }
            .element(theme, self.parts.strings.read(cx), window, cx)
            .into_any_element();
        GpuiSection { eyebrow: None, title: None, content, footer: Some(footer.into_any_element()) }
    }

    fn device_row(
        &self,
        device: &BridgeActiveDevice,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiRow {
        let removal = device.can_remove.then(|| {
            let id = SharedString::from(format!("device-more-{}", device.id));
            let focus = kept_focus(id.clone(), window, cx);
            (id, focus)
        });
        let strings = self.parts.strings.read(cx);
        let name: SharedString = device.name.clone().into();
        let mut row = GpuiRow::new(name.clone());
        if device.is_self {
            let note = text!(strings, Core, "ui.gpui.storage.destination").into_owned();
            row.note = Some(RowText { text: note.into(), tone: None });
        }
        if let Some((id, focus)) = removal {
            let more = text!(strings, Localizable, "More").into_owned();
            let remove: SharedString = text!(strings, Localizable, "Remove…").into_owned().into();
            let (page, device) = (cx.weak_entity(), device.id);
            let entries = Rc::new(move |_: &mut App| {
                let (page, name, remove) = (page.clone(), name.clone(), remove.clone());
                vec![MenuEntry::Item(GpuiMenuItem::new(remove, move |window, cx| {
                    // A released page has closed.
                    drop(page.update(cx, |page, cx| {
                        page.ask_to_remove(device, name.clone(), window, cx)
                    }));
                }))]
            });
            row.controls.push(
                GpuiMoreMenu {
                    control: Control::new(id, more, &focus).enabled(!self.changing),
                    look: MoreMenuLook::Plain,
                    concealed: false,
                    entries,
                    stack: self.parts.presentations.clone(),
                    theme,
                }
                .into_any_element(),
            );
        }
        row
    }

    /// The removed and replaced devices, closed until the person opens them.
    fn removed_section(
        &self,
        devices: &[BridgeFormerDevice],
        count: u32,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let count = i64::from(count);
        let label: SharedString =
            text!(strings, Localizable, "Removed devices (%lld)", count).into_owned().into();
        let direction = TextDirection::translated(strings);
        let rows: Vec<(SharedString, SharedString)> = if self.removed_open {
            devices
                .iter()
                .map(|device| {
                    (device.name.clone().into(), device.state.label(strings).into_owned().into())
                })
                .collect()
        } else {
            Vec::new()
        };
        let children: Vec<AnyElement> = rows
            .into_iter()
            .map(|(name, state)| removed_device(name, state, direction, theme, cx))
            .collect();
        let page = cx.weak_entity();
        let disclosure = GpuiDisclosure {
            control: Control::new("devices-removed", label.clone(), &self.removed),
            group_focus: self.removed_group.clone(),
            label: shot_text(label, cx).into_any_element(),
            expanded: self.removed_open,
            direction,
            theme,
        };
        let content = self.parts.strings.update(cx, |strings, cx| {
            disclosure.element(
                strings,
                move || children,
                move |open, _, cx| {
                    // A released page has closed.
                    drop(page.update(cx, |page, cx| page.set_removed_open(open, cx)));
                },
                window,
                cx,
            )
        });
        GpuiSection { eyebrow: None, title: None, content, footer: None }
    }

    /// The notice of a failed read of the people, with Retry, until that read answers again.
    fn read_failure(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<GpuiSection> {
        let error = self.membership.read(cx).people_error().read(cx).clone()?;
        let error = error.display_error(self.parts.strings.read(cx))?;
        let membership = self.membership.clone();
        let notice = FailedReadNotice {
            id: "devices-failed",
            title: None,
            look: NoticeLook::Filled(Default::default()),
            error,
            retry: Rc::new(move |_, cx| {
                membership.update(cx, |membership, cx| membership.retry(cx))
            }),
        }
        .element(&self.parts.presentations, &self.parts.strings, theme, window, cx);
        Some(self.notice_section(notice, theme, window, cx))
    }

    fn change_failure(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<GpuiSection> {
        let error = self.failure.as_ref()?;
        let notice = FailureNotice {
            id: "device-change-failed",
            title: None,
            error,
            look: NoticeLook::Filled(Default::default()),
            retry: None,
            details_focus: self.details.clone(),
        }
        .element(self.parts.presentations.downgrade(), &self.parts.strings, theme, cx);
        Some(self.notice_section(notice, theme, window, cx))
    }

    fn notice_section(
        &self,
        notice: AnyElement,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let content = GpuiBox { rows: vec![BoxRow::Notice(notice)], empty: None }
            .element(theme, self.parts.strings.read(cx), window, cx)
            .into_any_element();
        GpuiSection { eyebrow: None, title: None, content, footer: None }
    }

    /// This person's membership, none before the people are read.
    fn own(&self, cx: &App) -> Option<BridgeMember> {
        let people = self.membership.read(cx).people().read(cx).as_ref()?;
        people.own.as_ref().map(|own| own.membership.clone())
    }
}

/// One removed or replaced device's line in the open list.
fn removed_device(
    name: SharedString,
    state: SharedString,
    direction: TextDirection,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    direction
        .row(div())
        .py(ThemeSpace::RELATED)
        .gap(ThemeSpace::RELATED)
        .items_center()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .child(GpuiThemeTextStyle::BODY.styled_div(true).child(shot_text(name, cx)))
        .child(GpuiThemeTextStyle::DETAIL.styled_div(true).child(shot_text(state, cx)))
        .into_any_element()
}

impl<H: LibrarySessionHandle + LibraryCalls> Render for GpuiSettingsDevices<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let read_failure = self.read_failure(theme, window, cx);
        let change_failure = self.change_failure(theme, window, cx);
        let own = self.own(cx);
        let devices =
            own.as_ref().map(|own| self.devices_section(&own.active_devices, theme, window, cx));
        let removed = own.filter(|own| own.former_device_count > 0).map(|own| {
            self.removed_section(&own.former_devices, own.former_device_count, theme, window, cx)
        });
        let sections = [read_failure, change_failure, devices, removed];
        pane_column("settings-devices", sections.into_iter().flatten().collect(), theme, cx)
    }
}
