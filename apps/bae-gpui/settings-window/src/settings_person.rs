//! A person's page: their role, removing them from the library, and their devices.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{Label, MemberAccessWords, MemberRoleWords},
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeAdminChangePlace, BridgeLibraryMember,
};
use bae_gpui_bae_kit_services::{
    ImageCore, Library, LibraryCalls, LibrarySessionHandle, MembershipStore, SyncStatusStore,
};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiRow,
    GpuiSection, RowPress, RowPressKind,
};
use bae_gpui_components::{BoxRow, GpuiBox, GpuiNote};
use gpui::{
    AppContext, Context, Entity, FocusHandle, IntoElement, SharedString, Subscription, Window,
};

use crate::{
    admin_changes_section::AdminChangesSection,
    settings_devices::{DevicesOf, GpuiSettingsDevices},
    settings_pane_parts::SettingsPaneParts,
    settings_people::{display_name, GpuiSettingsPeople},
};

/// The page of the person with the member id it was opened for. It reads them while it shows.
pub(crate) struct GpuiSettingsPerson<H: LibrarySessionHandle> {
    member_id: String,
    membership: Entity<MembershipStore<H::MembershipReads>>,
    admin_changes: Entity<AdminChangesSection<H>>,
    devices: Entity<GpuiSettingsDevices<H>>,
    role: FocusHandle,
    remove: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl<H: LibrarySessionHandle + LibraryCalls + ImageCore> GpuiSettingsPerson<H> {
    pub(crate) fn new(
        member_id: String,
        parts: &SettingsPaneParts,
        membership: &Entity<MembershipStore<H::MembershipReads>>,
        sync_status: &SyncStatusStore,
        library: &Rc<Library<H>>,
        cx: &mut Context<GpuiSettingsPeople<H>>,
    ) -> Self {
        membership.update(cx, |membership, cx| membership.show_person(member_id.clone(), cx));
        let admin_changes = cx.new(|cx| {
            let place = BridgeAdminChangePlace::Member { member: member_id.clone() };
            let (parts, membership) = (parts.clone(), membership.clone());
            AdminChangesSection::new(parts, library.clone(), membership, place, cx)
        });
        let devices = cx.new(|cx| {
            let of = DevicesOf::Person(member_id.clone());
            let (parts, membership) = (parts.clone(), membership.clone());
            let sync_status = sync_status.clone();
            GpuiSettingsDevices::of(of, parts, membership, sync_status, library.clone(), cx)
        });
        let subscriptions = [
            cx.observe(&admin_changes, |_, _, cx| cx.notify()),
            cx.observe(&devices, |_, _, cx| cx.notify()),
        ];
        Self {
            member_id,
            membership: membership.clone(),
            admin_changes,
            devices,
            role: cx.focus_handle(),
            remove: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    pub(crate) fn member_id(&self) -> &str {
        &self.member_id
    }

    /// The person, none before their read answers.
    fn person<'a>(&self, cx: &'a gpui::App) -> Option<&'a BridgeLibraryMember> {
        self.membership.read(cx).shown_person(&self.member_id, cx).flatten()
    }

    /// The page's title: the person's name.
    pub(crate) fn title(&self, strings: &Strings, cx: &gpui::App) -> SharedString {
        match self.person(cx) {
            Some(person) => display_name(person, strings),
            None => text!(strings, Localizable, "This person").into_owned().into(),
        }
    }

    /// The admin's changes to this person, their role and removing them, and their devices.
    /// The role button and the removal are off while `changing`.
    pub(crate) fn sections(
        &self,
        changing: bool,
        parts: &SettingsPaneParts,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<GpuiSettingsPeople<H>>,
    ) -> Vec<GpuiSection> {
        let changes = AdminChangesSection::section(&self.admin_changes, theme, window, cx);
        let mut sections: Vec<GpuiSection> = changes.into_iter().collect();
        let Some(person) = self.person(cx).cloned() else { return sections };
        let strings = parts.strings.read(cx);
        let member = &person.membership;
        let mut role = GpuiRow::new(text!(strings, Localizable, "Role").into_owned());
        role.value = Some(member.role.label(strings).into_owned().into());
        if let Some(change) = member.role_change {
            let label = change.role.change_label(strings).into_owned();
            let (page, id) = (cx.weak_entity(), member.id.clone());
            role.controls.push(
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("person-role", label, &self.role)
                            .enabled(change.enabled && !changing),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| {
                            let id = id.clone();
                            // A released page has closed.
                            page.update_unless_released(cx, |page, cx| {
                                page.set_role(id, change.role, window, cx)
                            });
                        },
                        cx,
                    ),
            );
        }
        let mut rows = vec![BoxRow::Row(Box::new(role))];
        if member.can_remove {
            let label = text!(strings, Localizable, "Remove from library…").into_owned();
            let mut remove = GpuiRow::new(label);
            remove.enabled = !changing;
            let (page, person) = (cx.weak_entity(), person.clone());
            remove.press = Some(RowPress {
                kind: RowPressKind::Removes,
                id: "person-remove".into(),
                focus: self.remove.clone(),
                perform: Rc::new(move |window, cx| {
                    // A released page has closed.
                    page.update_unless_released(cx, |page, cx| {
                        page.ask_to_remove(&person, window, cx)
                    });
                }),
            });
            rows.push(BoxRow::Row(Box::new(remove)));
        }
        // Each member of a library reaches it the same way: with a key on S3, and through the
        // computer that keeps it where one does.
        let key = member.access.as_ref().and_then(|access| access.key_line(strings));
        let keeping = member.keeping_computer.as_ref().map(|computer| {
            let person = display_name(&person, strings);
            text!(
                strings,
                Localizable,
                "%@ keeps this library, so you cannot remove %@.",
                computer,
                &*person
            )
        });
        let footer = key.or(keeping).map(|line| GpuiNote(line.into_owned().into()));
        let footer = footer.map(|note| note.element(theme, cx).into_any_element());
        let content = GpuiBox { rows, empty: None }
            .element(theme, parts.strings.read(cx), window, cx)
            .into_any_element();
        sections.push(GpuiSection { eyebrow: None, title: None, content, footer });
        sections.extend(self.devices.update(cx, |devices, cx| devices.sections(theme, window, cx)));
        sections
    }
}
