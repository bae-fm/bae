//! The devices of one person that can open the library, and the ones removed: the page Your
//! devices, and the lists on another person's page.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{FactList, Label, LocalizedFailure},
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeActiveDevice, BridgeFormerDevice, BridgeMember,
};
use bae_gpui_bae_kit_services::{
    Library, LibraryCalls, LibrarySessionHandle, MembershipStore, SyncStatusStore,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, shot_elements::shown_text,
    view_work_counter::ViewWorkCounter, AlertButtonRole, AlertRequest, ButtonAction, ButtonKind,
    ButtonSize, ButtonTone, FailedReadNotice, FailureNotice, GpuiButton, GpuiMenuItem, GpuiRow,
    GpuiSection, MenuEntry, NoticeLook, RowText,
};
use bae_gpui_components::{
    BoxRow, GpuiBox, GpuiDisclosure, GpuiMoreMenu, GpuiSheetFooter, MoreMenuLook,
};
use gpui::{
    div, AnyElement, App, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window,
};

use crate::{
    device_change::DeviceChange,
    membership_read_failure::membership_read_failure,
    page_change::{Changes, PageChange, ShowsChanges},
    pane_column::pane_column,
    settings_add_device::GpuiSettingsAddDevice,
    settings_pane_parts::SettingsPaneParts,
};

/// Whose devices a list shows.
pub(crate) enum DevicesOf {
    /// This computer's person, on Your devices.
    Own,
    /// The person whose page is open, by their member id.
    Person(String),
}

pub struct GpuiSettingsDevices<H: LibrarySessionHandle> {
    of: DevicesOf,
    parts: SettingsPaneParts,
    library: Rc<Library<H>>,
    membership: Entity<MembershipStore<H::MembershipReads>>,
    sync_status: SyncStatusStore,
    /// The removals and confirmations that this page asked for.
    changes: Changes,
    /// Whether the list of removed devices is open.
    removed_open: bool,
    add: FocusHandle,
    removed: FocusHandle,
    removed_group: FocusHandle,
    details: FocusHandle,
    _subscriptions: [Subscription; 4],
}

impl<H: LibrarySessionHandle + LibraryCalls> GpuiSettingsDevices<H> {
    /// Your devices: this person's own.
    pub fn new(
        parts: SettingsPaneParts,
        membership: Entity<MembershipStore<H::MembershipReads>>,
        sync_status: SyncStatusStore,
        library: Rc<Library<H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::of(DevicesOf::Own, parts, membership, sync_status, library, cx)
    }

    pub(crate) fn of(
        of: DevicesOf,
        parts: SettingsPaneParts,
        membership: Entity<MembershipStore<H::MembershipReads>>,
        sync_status: SyncStatusStore,
        library: Rc<Library<H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let (people, person, read_error) = {
            let membership = membership.read(cx);
            let (people, person) = (membership.people().clone(), membership.person().clone());
            (people, person, membership.people_error().clone())
        };
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            match of {
                DevicesOf::Own => cx.observe(&people, |_, _, cx| cx.notify()),
                DevicesOf::Person(_) => cx.observe(&person, |_, _, cx| cx.notify()),
            },
            cx.observe(&read_error, |_, _, cx| cx.notify()),
        ];
        Self {
            of,
            parts,
            library,
            membership,
            sync_status,
            changes: Changes::default(),
            removed_open: false,
            add: cx.focus_handle(),
            removed: cx.focus_handle(),
            removed_group: cx.focus_handle(),
            details: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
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
        let id = window.window_handle().window_id();
        let change = PageChange::new(cx.weak_entity(), &self.parts, id);
        let change = DeviceChange::new(change, self.library.clone());
        let request = AlertRequest::confirmation(
            title,
            Some(message.into()),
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
            self.sync_status.clone(),
            self.parts.clone(),
            self.library.reporter().clone(),
            window,
            cx,
        );
    }

    /// The devices that can open the library, this one first. This person's own have
    /// Add device… under them, and another's are a section of their page.
    fn devices_section(
        &self,
        member: &BridgeMember,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let rows: Vec<BoxRow> = member
            .active_devices
            .iter()
            .map(|device| BoxRow::Row(Box::new(self.device_row(device, theme, window, cx))))
            .collect();
        let strings = self.parts.strings.read(cx);
        let title =
            (!member.is_self).then(|| text!(strings, Localizable, "Devices").into_owned().into());
        let footer = member.is_self.then(|| self.add_button(theme, cx));
        let content = GpuiBox { rows, empty: None }
            .element(theme, self.parts.strings.read(cx), window, cx)
            .into_any_element();
        GpuiSection { eyebrow: None, title, content, footer }
    }

    fn add_button(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let label = text!(self.parts.strings.read(cx), Localizable, "Add device…").into_owned();
        let page = cx.weak_entity();
        let add =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("devices-add", label, &self.add),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // A released page has closed.
                        page.update_unless_released(cx, |page, cx| page.add_device(window, cx));
                    },
                    cx,
                );
        GpuiSheetFooter { leading: Vec::new(), trailing: vec![add.into_any_element()] }
            .into_any_element()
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
        let here = device.is_self.then(|| text!(strings, Core, "ui.gpui.storage.destination"));
        let keeps = device.keeps_library.then(|| text!(strings, Localizable, "Keeps this library"));
        let note = FactList::joined([here, keeps], strings);
        row.note = (!note.is_empty()).then(|| RowText { text: note.into(), tone: None });
        if let Some((id, focus)) = removal {
            let more = text!(strings, Localizable, "More").into_owned();
            let remove: SharedString = text!(strings, Localizable, "Remove…").into_owned().into();
            let (page, device) = (cx.weak_entity(), device.id);
            let entries = Rc::new(move |_: &mut App| {
                let (page, name, remove) = (page.clone(), name.clone(), remove.clone());
                vec![MenuEntry::Item(GpuiMenuItem::new(remove, move |window, cx| {
                    // A released page has closed.
                    page.update_unless_released(cx, |page, cx| {
                        page.ask_to_remove(device, name.clone(), window, cx)
                    });
                }))]
            });
            row.controls.push(
                GpuiMoreMenu {
                    control: Control::new(id, more, &focus).enabled(!self.changes.running()),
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
        let children: Vec<AnyElement> =
            rows.into_iter().map(|(name, state)| removed_device(name, state, theme, cx)).collect();
        let page = cx.weak_entity();
        let disclosure = GpuiDisclosure {
            control: Control::new("devices-removed", label.clone(), &self.removed),
            group_focus: self.removed_group.clone(),
            label: shown_text(label, cx).into_any_element(),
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
                    page.update_unless_released(cx, |page, cx| page.set_removed_open(open, cx));
                },
                window,
                cx,
            )
        });
        GpuiSection { eyebrow: None, title: None, content, footer: None }
    }

    /// The notice of a failed read of the people, with Retry, until that read answers again.
    fn read_failure(&self, cx: &App) -> Option<FailedReadNotice> {
        let error = self.membership.read(cx).people_error().read(cx).clone()?;
        let error = error.display_error(self.parts.strings.read(cx))?;
        Some(membership_read_failure(&self.membership, "devices-failed", error))
    }

    fn change_failure(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<GpuiSection> {
        let error = self.changes.failure()?;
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

    /// The membership of the person whose devices show, none before it is read.
    fn member(&self, cx: &App) -> Option<BridgeMember> {
        let membership = self.membership.read(cx);
        match &self.of {
            DevicesOf::Own => {
                let people = membership.people().read(cx).as_ref()?;
                people.own.as_ref().map(|own| own.membership.clone())
            }
            DevicesOf::Person(id) => {
                let person = membership.shown_person(id, cx).flatten();
                person.map(|person| person.membership.clone())
            }
        }
    }

    /// The sections of the list: a failed read of this person's devices, why the last change
    /// failed, the devices, and the removed ones.
    pub(crate) fn sections(
        &mut self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<GpuiSection> {
        // Another person's page states its failed reads itself.
        let read_failure = match self.of {
            DevicesOf::Own => self.read_failure(cx),
            DevicesOf::Person(_) => None,
        };
        let read_failure = read_failure.map(|notice| {
            let (presentations, strings) = (&self.parts.presentations, &self.parts.strings);
            let notice = notice.element(presentations, strings, theme, window, cx);
            self.notice_section(notice, theme, window, cx)
        });
        let change_failure = self.change_failure(theme, window, cx);
        let member = self.member(cx);
        let devices = member.as_ref().map(|member| self.devices_section(member, theme, window, cx));
        let removed = member.filter(|member| member.former_device_count > 0).map(|member| {
            self.removed_section(
                &member.former_devices,
                member.former_device_count,
                theme,
                window,
                cx,
            )
        });
        [read_failure, change_failure, devices, removed].into_iter().flatten().collect()
    }
}

impl<H: LibrarySessionHandle> ShowsChanges for GpuiSettingsDevices<H> {
    fn changes(&mut self) -> &mut Changes {
        &mut self.changes
    }
}

/// One removed or replaced device's line in the open list.
fn removed_device(
    name: SharedString,
    state: SharedString,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    div()
        .flex()
        .py(ThemeSpace::RELATED)
        .gap(ThemeSpace::RELATED)
        .items_center()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .child(GpuiThemeTextStyle::BODY.styled_div(true).child(shown_text(name, cx)))
        .child(GpuiThemeTextStyle::DETAIL.styled_div(true).child(shown_text(state, cx)))
        .into_any_element()
}

impl<H: LibrarySessionHandle + LibraryCalls> Render for GpuiSettingsDevices<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let unread = self.membership.read(cx).people().read(cx).is_none();
        // With no people read, a failed read is all Your devices has to show.
        if let Some(notice) = self.read_failure(cx).filter(|_| unread) {
            let (presentations, strings) = (&self.parts.presentations, &self.parts.strings);
            return notice.centered_element(presentations, strings, theme, window, cx);
        }
        let sections = self.sections(theme, window, cx);
        pane_column("settings-devices", sections, theme, cx)
    }
}
