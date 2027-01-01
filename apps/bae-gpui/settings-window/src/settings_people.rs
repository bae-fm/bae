//! People and devices: the library's people and devices, on pages of their own. The first page
//! has You and People, one row for each other person with the invites this computer has open. An
//! admin's person row opens that person's page. A request to join opens its sheet.

use std::{
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{
        FactList, InviteWords, Label, LocalizedFailure, MemberAccessWords, PendingReasonFailure,
        StatusTone,
    },
    strings::Strings,
    text,
    theme::GpuiTheme,
    BridgeAdminChangePlace, BridgeError, BridgeHistorySharing, BridgeInvite, BridgeInviteEntry,
    BridgeInviteProgress, BridgeInviteShown, BridgeLibraryMember, BridgeMember, BridgeMemberRole,
    BridgeMessage, BridgePictureTurn, BridgeRefusedInvite, BridgeStorageLocation, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::{
    ConfigStore, DeviceTimeZone, ImageCore, ImageStore, InviteStorage, Library, LibraryCalls,
    LibrarySessionHandle, MembershipStore, Sync, SyncStatusStore,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, view_work_counter::ViewWorkCounter, AlertButtonRole,
    AlertRequest, ButtonAction, ButtonKind, ButtonSize, ButtonTone, FailedReadNotice,
    FailureNotice, GpuiButton, GpuiRow, GpuiSection, NoticeLook, RowPress, RowPressKind, RowText,
    WindowAction,
};
use bae_gpui_components::{Avatar, BoxRow, GpuiBox, GpuiSheetFooter};
use gpui::{
    div, px, AnyElement, AnyView, App, AppContext, Context, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Render, SharedString, StyleRefinement, Styled,
    Subscription, Window,
};

use crate::{
    admin_changes_section::AdminChangesSection,
    device_change::removal_failed,
    membership_read_failure::membership_read_failure,
    page_change::{Changes, PageChange, ShowsChanges},
    pane_column::pane_column,
    picture_row::ChoosePicture,
    settings_devices::GpuiSettingsDevices,
    settings_pane_parts::SettingsPaneParts,
    settings_person::GpuiSettingsPerson,
    GpuiInviteParts, GpuiPageHeading, GpuiSettingsInvite, GpuiSettingsInviteCode, PageBack,
};

mod you;

/// The side of a person's picture in their row.
const PICTURE_SIDE: f32 = 28.;

/// The stores of the open library that People and devices reads, and what it asks the app's
/// window to do.
pub struct PeoplePageStores<H: LibrarySessionHandle> {
    membership: Entity<MembershipStore<H::MembershipReads>>,
    sync_status: SyncStatusStore,
    zone: Entity<DeviceTimeZone>,
    config: ConfigStore,
    images: ImageStore<H>,
    choose_picture: ChoosePicture,
}

impl<H: LibrarySessionHandle> PeoplePageStores<H> {
    pub fn new(
        membership: Entity<MembershipStore<H::MembershipReads>>,
        sync_status: SyncStatusStore,
        zone: Entity<DeviceTimeZone>,
        config: ConfigStore,
        images: ImageStore<H>,
        choose_picture: ChoosePicture,
    ) -> Self {
        Self { membership, sync_status, zone, config, images, choose_picture }
    }
}

impl<H: LibrarySessionHandle> Clone for PeoplePageStores<H> {
    fn clone(&self) -> Self {
        Self {
            membership: self.membership.clone(),
            sync_status: self.sync_status.clone(),
            zone: self.zone.clone(),
            config: self.config.clone(),
            images: self.images.clone(),
            choose_picture: self.choose_picture.clone(),
        }
    }
}

/// The way back from People and devices to the pane that opened it.
pub struct LibraryBack {
    pub focus: FocusHandle,
    pub back: WindowAction,
}

/// The invite sheet that the page opens.
enum Sheet {
    NewInvite(InviteStorage),
    Code { invite_id: String, location: BridgeStorageLocation },
}

/// The page that shows.
enum Subpage<H: LibrarySessionHandle> {
    People { admin_changes: Entity<AdminChangesSection<H>>, _changed: Subscription },
    Person(GpuiSettingsPerson<H>),
    Devices(Entity<GpuiSettingsDevices<H>>),
}

struct Focuses {
    rename: FocusHandle,
    history: FocusHandle,
    devices: FocusHandle,
    invite: FocusHandle,
    choose_picture: FocusHandle,
    remove_picture: FocusHandle,
    details: FocusHandle,
}

pub struct GpuiSettingsPeople<H: LibrarySessionHandle> {
    parts: SettingsPaneParts,
    stores: PeoplePageStores<H>,
    library: Rc<Library<H>>,
    back: LibraryBack,
    subpage: Subpage<H>,
    /// The changes that this page asked for.
    changes: Changes,
    /// Who sees new plays as the person chose it, while its write runs.
    chosen_sharing: Option<HeldWhileWriting<BridgeHistorySharing>>,
    /// The invites whose request's sheet the person closed; the invite's row opens it again.
    closed: BTreeSet<String>,
    /// The invite whose sheet is open.
    sheet_invite: Option<String>,
    /// The invite whose waiting request a sheet has shown.
    requested: Option<String>,
    focuses: Focuses,
    /// The focus of each person's row, by their member id, which going back gives the keys to.
    person_rows: HashMap<String, FocusHandle>,
    _subscriptions: Vec<Subscription>,
}

impl<H: LibrarySessionHandle + LibraryCalls + ImageCore> GpuiSettingsPeople<H> {
    /// The page, which reads what it shows until it is dropped.
    pub fn new(
        parts: SettingsPaneParts,
        stores: PeoplePageStores<H>,
        library: Rc<Library<H>>,
        back: LibraryBack,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let membership = stores.membership.read(cx);
        let (people, self_is_admin, invites, person, waiting) = (
            membership.people().clone(),
            membership.self_is_admin().clone(),
            membership.invite_entries().clone(),
            membership.person().clone(),
            membership.waiting_request().clone(),
        );
        let read_error = membership.error().clone();
        let subscriptions = vec![
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&people, |_, _, cx| cx.notify()),
            cx.observe(&self_is_admin, |_, _, cx| cx.notify()),
            cx.observe(&invites, |_, _, cx| cx.notify()),
            cx.observe(&read_error, |_, _, cx| cx.notify()),
            cx.observe(&stores.zone, |_, _, cx| cx.notify()),
            cx.observe_in(&person, window, |page, _, window, cx| page.follow_person(window, cx)),
            cx.observe_in(&waiting, window, |page, _, window, cx| {
                page.open_waiting_request(window, cx)
            }),
            // A request waits while a sheet or an alert covers the window.
            cx.observe_in(&parts.presentations, window, |page, _, window, cx| {
                page.open_waiting_request(window, cx)
            }),
        ];
        stores
            .membership
            .update(cx, |membership, cx| membership.show_waiting_request(BTreeSet::new(), cx));
        cx.on_release(|page, cx| {
            page.stores.membership.update(cx, |membership, cx| {
                membership.hide_person(cx);
                membership.hide_waiting_request(cx);
            });
        })
        .detach();
        let focuses = Focuses {
            rename: cx.focus_handle(),
            history: cx.focus_handle(),
            devices: cx.focus_handle(),
            invite: cx.focus_handle(),
            choose_picture: cx.focus_handle(),
            remove_picture: cx.focus_handle(),
            details: cx.focus_handle(),
        };
        let subpage = Self::people_subpage(&parts, &stores, &library, cx);
        Self {
            parts,
            stores,
            library,
            back,
            subpage,
            changes: Changes::default(),
            chosen_sharing: None,
            closed: BTreeSet::new(),
            sheet_invite: None,
            requested: None,
            focuses,
            person_rows: HashMap::new(),
            _subscriptions: subscriptions,
        }
    }

    fn people_subpage(
        parts: &SettingsPaneParts,
        stores: &PeoplePageStores<H>,
        library: &Rc<Library<H>>,
        cx: &mut Context<Self>,
    ) -> Subpage<H> {
        let admin_changes = cx.new(|cx| {
            let (parts, membership) = (parts.clone(), stores.membership.clone());
            let place = BridgeAdminChangePlace::Members;
            AdminChangesSection::new(parts, library.clone(), membership, place, cx)
        });
        let changed = cx.observe(&admin_changes, |_, _, cx| cx.notify());
        Subpage::People { admin_changes, _changed: changed }
    }

    /// Goes to `subpage`, with the keys on its Back button.
    fn show(&mut self, subpage: Subpage<H>, window: &mut Window, cx: &mut Context<Self>) {
        self.subpage = subpage;
        window.focus(&self.back.focus, cx);
        cx.notify();
    }

    fn open_person(&mut self, member_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let (membership, library) = (&self.stores.membership, &self.library);
        let status = &self.stores.sync_status;
        let person =
            GpuiSettingsPerson::new(member_id, &self.parts, membership, status, library, cx);
        self.changes.show_failure(None);
        self.show(Subpage::Person(person), window, cx);
    }

    fn open_devices(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (parts, membership) = (self.parts.clone(), self.stores.membership.clone());
        let (status, library) = (self.stores.sync_status.clone(), self.library.clone());
        let devices = cx.new(|cx| GpuiSettingsDevices::new(parts, membership, status, library, cx));
        self.changes.show_failure(None);
        self.show(Subpage::Devices(devices), window, cx);
    }

    /// Goes back from a person's page or Your devices to the first page, with the keys on the row
    /// that opened it.
    fn close_subpage(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let row = match &self.subpage {
            Subpage::People { .. } => return,
            Subpage::Person(person) => {
                let row = self.person_rows.get(person.member_id()).cloned();
                self.stores.membership.update(cx, |membership, cx| membership.hide_person(cx));
                row
            }
            Subpage::Devices(_) => Some(self.focuses.devices.clone()),
        };
        self.subpage = Self::people_subpage(&self.parts, &self.stores, &self.library, cx);
        if let Some(row) = row {
            window.focus(&row, cx);
        }
        cx.notify();
    }

    /// Goes back from the page of a person who has left the library. An answer about another
    /// person, which arrives late, leaves the page as it is.
    fn follow_person(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Subpage::Person(person) = &self.subpage {
            let membership = self.stores.membership.read(cx);
            if matches!(membership.shown_person(person.member_id(), cx), Some(None)) {
                self.close_subpage(window, cx);
            }
        }
        cx.notify();
    }

    /// Opens one of the invite sheets over the page's window.
    fn open_sheet(&self, sheet: Sheet, window: &mut Window, cx: &mut Context<Self>) {
        let parts = GpuiInviteParts::new(
            self.library.sync(),
            self.stores.membership.clone(),
            self.stores.sync_status.clone(),
            self.stores.zone.clone(),
            self.parts.ui.clone(),
            self.parts.unanswered().clone(),
            self.library.reporter().clone(),
            self.parts.presentations.downgrade(),
            self.parts.theme.clone(),
            self.parts.strings.clone(),
        );
        let page = cx.weak_entity();
        match sheet {
            Sheet::NewInvite(storage) => {
                let created = move |invite_id: String, window: &mut Window, cx: &mut App| {
                    // A released page shows no code.
                    page.update_unless_released(cx, |page, cx| {
                        page.open_code(invite_id, window, cx)
                    });
                };
                GpuiSettingsInvite::open(parts, storage, created, window, cx);
            }
            Sheet::Code { invite_id, location } => {
                let dismissed = move |undecided: Option<String>, _: &mut Window, cx: &mut App| {
                    // A released page reads no request.
                    page.update_unless_released(cx, |page, cx| page.code_dismissed(undecided, cx));
                };
                GpuiSettingsInviteCode::open(parts, invite_id, location, dismissed, window, cx);
            }
        }
    }

    /// Where the library is stored, which an invite shares. Only a library with storage opens
    /// this page, so finding none is a bug.
    fn invite_location(&mut self, cx: &mut Context<Self>) -> Option<BridgeStorageLocation> {
        let location = self.stores.config.storage(cx).cloned();
        if location.is_none() {
            let detail = "People and devices found no recorded storage to invite to";
            self.library.reporter().report("Open an invite", detail);
            let strings = self.parts.strings.read(cx);
            self.changes.show_failure(BridgeError::internal(detail).display_error(strings));
            cx.notify();
        }
        location
    }

    /// Opens the form of a new invite, whose code shows once it is made.
    fn invite(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(location) = self.invite_location(cx) else { return };
        let storage = match InviteStorage::try_from(&location) {
            Ok(storage) => storage,
            Err(error) => {
                self.changes.show_failure(error.display_error(self.parts.strings.read(cx)));
                cx.notify();
                return;
            }
        };
        self.open_sheet(Sheet::NewInvite(storage), window, cx);
    }

    /// Opens the sheet of the invite `invite_id`: its code, or its request to decide.
    fn open_code(&mut self, invite_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(location) = self.invite_location(cx) else { return };
        self.sheet_invite = Some(invite_id.clone());
        self.open_sheet(Sheet::Code { invite_id, location }, window, cx);
    }

    /// The code's sheet closed, over the invite `undecided` when its request still waits.
    fn code_dismissed(&mut self, undecided: Option<String>, cx: &mut Context<Self>) {
        self.sheet_invite = None;
        if let Some(invite_id) = undecided {
            self.closed.insert(invite_id);
            self.read_waiting_request(cx);
        }
    }

    fn read_waiting_request(&self, cx: &mut Context<Self>) {
        let closed = self.closed.clone();
        self.stores
            .membership
            .update(cx, |membership, cx| membership.show_waiting_request(closed, cx));
    }

    /// Opens the sheet of the first request that waits, once for each, when nothing covers the
    /// window.
    fn open_waiting_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let waiting = self.stores.membership.read(cx).waiting_request().read(cx);
        // An answer for an earlier set of closed requests may hold one that is closed now.
        let Some(shown) = waiting.as_ref().filter(|shown| shown.key == self.closed) else {
            return;
        };
        let Some(invite_id) = shown.value.as_ref().map(|invite| invite.id.clone()) else {
            self.requested = None;
            return;
        };
        if self.sheet_invite.as_ref() == Some(&invite_id) {
            self.requested = Some(invite_id);
        } else if self.requested.as_ref() != Some(&invite_id)
            && !self.parts.presentations.read(cx).is_modal_open()
        {
            self.requested = Some(invite_id.clone());
            self.open_code(invite_id, window, cx);
        }
    }

    /// Opens an invite from its row, which opens a request the person closed again.
    fn open_invite(&mut self, invite_id: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.closed.remove(&invite_id) {
            self.read_waiting_request(cx);
        }
        self.open_code(invite_id, window, cx);
    }

    fn page_change(&self, window: &Window, cx: &Context<Self>) -> PageChange<Self> {
        let window = window.window_handle().window_id();
        PageChange::new(cx.weak_entity(), &self.parts, window)
    }

    fn dismiss_refused(&mut self, operation: i64, window: &mut Window, cx: &mut Context<Self>) {
        let call = self.library.sync().dismiss_refused_invite(operation);
        let change = self.page_change(window, cx);
        change.run("Dismiss a refused invite", removal_failed, call, |(), _| (), cx);
    }

    pub(crate) fn set_role(
        &mut self,
        member_id: String,
        role: BridgeMemberRole,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let call = self.library.sync().set_member_role(member_id, role);
        let change = self.page_change(window, cx);
        change.run("Change a role", role_change_failed, call, |(), _| (), cx);
    }

    /// Asks before removing `person` from the library.
    pub(crate) fn ask_to_remove(
        &mut self,
        person: &BridgeLibraryMember,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let strings = self.parts.strings.read(cx);
        let name = display_name(person, strings);
        let title = text!(strings, Localizable, "Remove %@?", &*name).into_owned().into();
        let mut message = text!(
            strings,
            Localizable,
            "They lose access to the library. Their private history and private playlists are deleted; what they shared stays."
        )
        .into_owned();
        let access = person.membership.access.as_ref();
        if let Some(forget) = access.and_then(|access| access.forget_line(strings)) {
            message = format!("{message}\n\n{forget}");
        }
        let remove = text!(strings, Localizable, "Remove").into_owned().into();
        // The question stays when the page closes under it, so its answer needs no page.
        let page = cx.weak_entity();
        let change = self.page_change(window, cx);
        let library = self.library.clone();
        let member_id = person.membership.id.clone();
        let request = AlertRequest::confirmation(
            title,
            Some(message.into()),
            remove,
            AlertButtonRole::Destructive,
            strings,
            Rc::new(move |window, cx| {
                let call = library.sync().remove_member(member_id.clone());
                // A closed page has no person's page to go back from.
                page.update_unless_released(cx, |page, cx| page.close_subpage(window, cx));
                change.run("Remove a person", removal_failed, call, |(), _| (), cx);
            }),
        );
        self.parts.presentations.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }

    /// A button of one of the rows, which runs `press` on the page.
    fn action(
        &self,
        press: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> WindowAction {
        let page = cx.weak_entity();
        Rc::new(move |window, cx| {
            // A released page has closed.
            page.update_unless_released(cx, |page, cx| press(page, window, cx));
        })
    }

    fn button(
        &self,
        id: &'static str,
        label: SharedString,
        focus: &FocusHandle,
        enabled: bool,
        look: GpuiButton,
        press: WindowAction,
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> AnyElement {
        look.element(
            Control::new(id, label, focus).enabled(enabled),
            theme,
            ButtonAction::Press,
            move |window, cx| press(window, cx),
            cx,
        )
        .into_any_element()
    }

    /// A row that opens a page, with `value` before its chevron.
    fn page_row(
        &self,
        label: SharedString,
        value: SharedString,
        id: ElementId,
        focus: &FocusHandle,
        press: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> GpuiRow {
        let mut row = GpuiRow::new(label);
        row.value = Some(value.into());
        row.press = Some(RowPress {
            kind: RowPressKind::OpensPage,
            id,
            focus: focus.clone(),
            perform: self.action(press, cx),
        });
        row
    }

    fn section(
        title: Option<SharedString>,
        rows: Vec<BoxRow>,
        footer: Option<AnyElement>,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> GpuiSection {
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        GpuiSection { eyebrow: None, title, content, footer }
    }

    /// The notice of a failed read, with Retry, until that read answers again.
    fn read_failure(&self, cx: &App) -> Option<FailedReadNotice> {
        let error = self.stores.membership.read(cx).error().read(cx).clone()?;
        let error = error.display_error(self.parts.strings.read(cx))?;
        Some(membership_read_failure(&self.stores.membership, "people-failed", error))
    }

    /// The notices of a failed read, with Retry, and of the last change that failed.
    fn failures(
        &self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<GpuiSection> {
        let mut rows = Vec::new();
        if let Some(notice) = self.read_failure(cx) {
            let (presentations, strings) = (&self.parts.presentations, &self.parts.strings);
            rows.push(BoxRow::Notice(notice.element(presentations, strings, theme, window, cx)));
        }
        if let Some(error) = self.changes.failure() {
            let notice = FailureNotice {
                id: "people-change-failed",
                title: None,
                error,
                look: NoticeLook::Filled(Default::default()),
                retry: None,
                details_focus: self.focuses.details.clone(),
            };
            let presentations = self.parts.presentations.downgrade();
            rows.push(BoxRow::Notice(notice.element(
                presentations,
                &self.parts.strings,
                theme,
                cx,
            )));
        }
        if rows.is_empty() {
            return None;
        }
        let strings = self.parts.strings.clone();
        let content = strings.update(cx, |strings, cx| {
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element()
        });
        Some(GpuiSection { eyebrow: None, title: None, content, footer: None })
    }

    /// A person's picture, or their initials while they have none.
    fn picture(
        &self,
        id: ElementId,
        member_id: &str,
        initials: &str,
        version: Option<&str>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (side, turn) = (px(PICTURE_SIDE), BridgePictureTurn::Visible);
        let images = &self.stores.images;
        Avatar::load(id, member_id, initials, version, side, theme, turn, images, window, cx)
    }

    /// The other people, then the invites, with *Invite…* under them for an admin. None before
    /// the people are read.
    fn people_section(
        &mut self,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<GpuiSection> {
        let membership = self.stores.membership.read(cx);
        let others = membership.people().read(cx).as_ref()?.others.clone();
        let entries = membership.invite_entries().read(cx).clone();
        let is_admin = *membership.self_is_admin().read(cx);
        let mut rows = Vec::new();
        for person in &others {
            rows.push(BoxRow::Row(Box::new(self.person_row(person, is_admin, theme, window, cx))));
        }
        for entry in &entries {
            let row = match entry {
                BridgeInviteEntry::Open { invite } => self.invite_row(invite, theme, window, cx),
                BridgeInviteEntry::Refused { refused } => {
                    self.refused_row(refused, theme, window, cx)
                }
            };
            rows.push(BoxRow::Row(Box::new(row)));
        }
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "People").into_owned().into();
        let footer = is_admin.then(|| {
            let invite = text!(strings, Localizable, "Invite…").into_owned().into();
            let invite = self.button(
                "people-invite",
                invite,
                &self.focuses.invite,
                true,
                GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
                self.action(Self::invite, cx),
                theme,
                cx,
            );
            GpuiSheetFooter { leading: Vec::new(), trailing: vec![invite] }.into_any_element()
        });
        let strings = self.parts.strings.clone();
        Some(strings.update(cx, |strings, cx| {
            Self::section(Some(title), rows, footer, theme, strings, window, cx)
        }))
    }

    fn person_row(
        &mut self,
        person: &BridgeLibraryMember,
        is_admin: bool,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiRow {
        let member = &person.membership;
        let id = member.id.clone();
        let profile = person.profile.as_ref();
        let picture = self.picture(
            ElementId::Name(format!("person-picture-{id}").into()),
            &id,
            profile.map_or("", |profile| profile.initials.as_str()),
            profile.and_then(|profile| profile.avatar_version.as_deref()),
            theme,
            window,
            cx,
        );
        let strings = self.parts.strings.read(cx);
        let name = display_name(person, strings);
        let role = member.role.label(strings).into_owned();
        let facts = [Some(role), Some(device_count(member, strings))];
        let value: SharedString = FactList::joined(facts, strings).into();
        // Only an admin has anything to do on a person's page.
        let mut row = if is_admin {
            let focus = self.person_rows.entry(id.clone()).or_insert_with(|| cx.focus_handle());
            let focus = focus.clone();
            let row_id = ElementId::Name(format!("person-{id}").into());
            let open = move |page: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                page.open_person(id.clone(), window, cx)
            };
            self.page_row(name, value, row_id, &focus, open, cx)
        } else {
            let mut row = GpuiRow::new(name);
            row.value = Some(value.into());
            row
        };
        row.lead = Some(picture);
        row.strong = true;
        row
    }

    /// An open invite: the address it shares with, marked invited, which opens it. One that names
    /// nobody, as in a library that a computer keeps, says the role it gives, when the person made
    /// it and when it ends. Once approval has begun the row is the person's name, marked joining,
    /// and opens nothing.
    fn invite_row(
        &mut self,
        invite: &BridgeInvite,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiRow {
        let id = invite.id.clone();
        let joining = match &invite.shown {
            BridgeInviteShown::Code {
                progress: BridgeInviteProgress::Joining { name, initials },
                ..
            } => Some((name.clone(), initials.clone())),
            BridgeInviteShown::Granting
            | BridgeInviteShown::WaitingForStorage
            | BridgeInviteShown::Code { .. } => None,
        };
        let initials = match &joining {
            Some((_, initials)) => Some(initials),
            None => invite.label_initials.as_ref(),
        };
        let picture = initials.map(|initials| {
            self.picture(
                ElementId::Name(format!("invite-picture-{id}").into()),
                "",
                initials,
                None,
                theme,
                window,
                cx,
            )
        });
        let strings = self.parts.strings.read(cx);
        let mut row = match joining {
            Some((name, _)) => {
                let mut row = GpuiRow::new(name);
                row.chip = Some(text!(strings, Localizable, "Joining").into_owned().into());
                row.value = invite.label.clone().map(Into::into);
                row
            }
            None => {
                let mut row = match &invite.label {
                    Some(label) => {
                        let mut row = GpuiRow::new(label.clone());
                        row.chip = Some(text!(strings, Localizable, "Invited").into_owned().into());
                        row
                    }
                    None => {
                        let mut row = GpuiRow::new(invite.role_line(strings).into_owned());
                        let zone = self.stores.zone.read(cx).snapshot();
                        let times = invite.lifetime_line(zone.as_ref(), strings);
                        row.note = times.map(|line| RowText { text: line.into(), tone: None });
                        row
                    }
                };
                if matches!(invite.shown, BridgeInviteShown::WaitingForStorage) {
                    let waits = text!(strings, Localizable, "Shares access once online");
                    row.value = Some(waits.into_owned().into());
                }
                if let Some(held) = &invite.held {
                    row.note = Some(RowText {
                        text: held.reason.display_error(strings).line.into(),
                        tone: Some(StatusTone::Danger),
                    });
                }
                let focus = kept_focus(ElementId::Name(format!("invite-{id}").into()), window, cx);
                row.press = Some(RowPress {
                    kind: RowPressKind::OpensPage,
                    id: ElementId::Name(format!("invite-{id}").into()),
                    focus,
                    perform: self.action(
                        move |page, window, cx| page.open_invite(id.clone(), window, cx),
                        cx,
                    ),
                });
                row
            }
        };
        row.lead = picture;
        row.strong = true;
        row
    }

    /// An invite a sharing refusal ended: the address it was to share with, why the provider
    /// refused, and *Dismiss*.
    fn refused_row(
        &mut self,
        refused: &BridgeRefusedInvite,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiRow {
        let operation = refused.operation;
        let picture = self.picture(
            ElementId::Name(format!("refused-picture-{operation}").into()),
            "",
            &refused.address_initials,
            None,
            theme,
            window,
            cx,
        );
        let id = ElementId::Name(format!("refused-dismiss-{operation}").into());
        let focus = kept_focus(id.clone(), window, cx);
        let strings = self.parts.strings.read(cx);
        let mut row = GpuiRow::new(refused.address.clone());
        let key = refused.reason_key.clone();
        let reason = strings.message(&BridgeMessage { key, args: Vec::new() });
        let note = text!(strings, Localizable, "Could not invite: %@", &*reason).into_owned();
        row.note = Some(RowText { text: note.into(), tone: Some(StatusTone::Danger) });
        let dismiss = text!(strings, Localizable, "Dismiss").into_owned();
        let press =
            self.action(move |page, window, cx| page.dismiss_refused(operation, window, cx), cx);
        let look =
            GpuiButton::new(ButtonKind::Borderless, ButtonSize::Regular, ButtonTone::Inherited);
        row.controls.push(look.element(
            Control::new(id, dismiss, &focus).enabled(!self.changes.running()),
            theme,
            ButtonAction::Press,
            move |window, cx| press(window, cx),
            cx,
        ));
        row.lead = Some(picture);
        row.strong = true;
        row
    }

    fn heading(&self, strings: &Strings, cx: &Context<Self>) -> GpuiPageHeading {
        let people: SharedString =
            text!(strings, Localizable, "People and devices").into_owned().into();
        let (title, destination, back) = match &self.subpage {
            Subpage::People { .. } => {
                let library = text!(strings, Localizable, "Library").into_owned().into();
                (people, library, self.back.back.clone())
            }
            Subpage::Person(person) => {
                let title = person.title(strings, cx);
                (title, people, self.action(Self::close_subpage, cx))
            }
            Subpage::Devices(_) => {
                let title = text!(strings, Localizable, "Your devices").into_owned().into();
                (title, people, self.action(Self::close_subpage, cx))
            }
        };
        let back = PageBack { destination, focus: self.back.focus.clone(), back };
        GpuiPageHeading { title, back: Some(back) }
    }
}

impl<H: LibrarySessionHandle> ShowsChanges for GpuiSettingsPeople<H> {
    fn changes(&mut self) -> &mut Changes {
        &mut self.changes
    }
}

impl<H: LibrarySessionHandle + LibraryCalls + ImageCore> Render for GpuiSettingsPeople<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let body = match &self.subpage {
            // Your devices renders only for its own changes, not the page's.
            Subpage::Devices(devices) => AnyView::from(devices.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
            Subpage::Person(_) => {
                let mut sections: Vec<_> = self.failures(theme, window, cx).into_iter().collect();
                if let Subpage::Person(person) = &self.subpage {
                    let changing = self.changes.running();
                    sections.extend(person.sections(changing, &self.parts, theme, window, cx));
                }
                pane_column("settings-person", sections, theme, cx)
            }
            Subpage::People { admin_changes, .. } => {
                let admin_changes = admin_changes.clone();
                let unread = self.stores.membership.read(cx).people().read(cx).is_none();
                // With no people read, a failed read is all the page has to show.
                if let Some(notice) = self.read_failure(cx).filter(|_| unread) {
                    let (presentations, strings) = (&self.parts.presentations, &self.parts.strings);
                    notice.centered_element(presentations, strings, theme, window, cx)
                } else {
                    let failures = self.failures(theme, window, cx);
                    let changes = AdminChangesSection::section(&admin_changes, theme, window, cx);
                    let you = self.you_section(theme, window, cx);
                    let people = self.people_section(theme, window, cx);
                    let sections = [failures, changes, you, people];
                    let sections = sections.into_iter().flatten().collect();
                    pane_column("settings-people", sections, theme, cx)
                }
            }
        };
        let strings = self.parts.strings.read(cx);
        let heading = self.heading(strings, cx).element(theme, strings, cx);
        div()
            .id("settings-people-page")
            .size_full()
            .flex()
            .flex_col()
            .child(heading)
            .child(div().flex_1().min_h_0().child(body))
    }
}

/// How many devices a person has in the library.
fn device_count(member: &BridgeMember, strings: &Strings) -> String {
    let count = i64::from(member.active_device_count);
    text!(strings, Localizable, "%lld devices", count).into_owned()
}

/// The name of a person, or that they have none yet.
pub(crate) fn display_name(person: &BridgeLibraryMember, strings: &Strings) -> SharedString {
    match &person.profile {
        Some(profile) => profile.name.clone().into(),
        None => text!(strings, Localizable, "No profile yet").into_owned().into(),
    }
}

fn role_change_failed(strings: &Strings) -> String {
    text!(strings, Localizable, "Role change failed").into_owned()
}
