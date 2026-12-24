use std::{
    collections::{BTreeSet, HashMap},
    future::Future,
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    diagnostics::report_bug, BridgeAddDeviceStatus, BridgeAdminChangePlace, BridgeAdminChanges,
    BridgeError, BridgeInvite, BridgeInviteEntry, BridgeLibraryMember, BridgeMembersView,
    BridgeProfile, BugReporter,
};
use bae_gpui_bae_kit_store::{
    Delivery, PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, AppContext, Context, Entity, EntityId};

use crate::{playback_store::write, AddDeviceFace, KeyedRead, MembershipReads, Shown};

type AdminChangesRead = KeyedRead<BridgeAdminChangePlace, BridgeAdminChanges>;
/// An invite sheet's read: the id it last answered for, and the invite, none once it has ended.
pub type ShownInvite = Option<Shown<String, Option<BridgeInvite>>>;

/// What a read of admin changes answered last, and why it failed last.
type AdminChangesAnswers<'a> = (
    &'a Entity<Option<Shown<BridgeAdminChangePlace, BridgeAdminChanges>>>,
    &'a Entity<Option<Shown<BridgeAdminChangePlace, BridgeError>>>,
);

/// The store's members joined with their profiles, the invites this device has open and the admin
/// changes it asked for. The store reads whether this device's person is an admin, and core's
/// joined list of the people, for as long as the library is open, from `start`. It reads the rest
/// while a screen shows it, from `show` to `hide`: it subscribes to the requested profile and the
/// invites. A person's page reads that person by member id, and each place that shows admin changes
/// reads its own changes by the place.
pub struct MembershipStore<R> {
    reads: Arc<R>,
    unanswered: UnansweredCount,
    reporter: Arc<dyn BugReporter>,
    log: Rc<dyn Fn(&BridgeError)>,
    people: Entity<Option<BridgeMembersView>>,
    self_is_admin: Entity<bool>,
    /// Why the last answer of the membership read was a failure, until that read answers again.
    self_is_admin_error: Entity<Option<BridgeError>>,
    person: KeyedRead<String, Option<BridgeLibraryMember>>,
    invite_entries: Entity<Vec<BridgeInviteEntry>>,
    waiting_request: KeyedRead<BTreeSet<String>, Option<BridgeInvite>>,
    /// Each open invite sheet's read of its invite, by the sheet's entity.
    invites: HashMap<EntityId, KeyedRead<String, Option<BridgeInvite>>>,
    /// The admin changes this device asked for that show with the library's name.
    library_admin_changes: AdminChangesRead,
    /// The admin changes that show on the page of People and devices that is open.
    page_admin_changes: AdminChangesRead,
    /// The last failed read, until `retry` or `hide`.
    error: Entity<Option<BridgeError>>,
    /// Why the last answer of the people read was a failure, until that read answers again.
    people_error: Entity<Option<BridgeError>>,
    /// Why the last answer of the followed pairing's status was a failure, until that read answers
    /// again.
    add_device_error: Entity<Option<BridgeError>>,
    add_device_status: Entity<Option<BridgeAddDeviceStatus>>,
    add_device_face: Entity<AddDeviceFace>,
    /// The reads of the membership and the people, from `start`.
    members_reads: Option<[ScreenSubscription; 2]>,
    /// The read of the invites, while a screen shows it.
    invites_read: Option<ScreenSubscription>,
    /// Whether a screen of People and devices is open, from `show` to `hide`, whether or not
    /// another screen covers what reads.
    is_shown: bool,
    /// The pairing whose status is read, and the read.
    following: Option<(String, ScreenSubscription)>,
}

impl<R: MembershipReads + 'static> MembershipStore<R> {
    /// `log` hears each failed read and cancellation, and `reporter` a pairing that could not be
    /// ended.
    pub fn new(
        reads: Arc<R>,
        unanswered: &UnansweredCount,
        reporter: Arc<dyn BugReporter>,
        log: impl Fn(&BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            reads,
            unanswered: unanswered.clone(),
            reporter,
            log: Rc::new(log),
            people: cx.new(|_| None),
            self_is_admin: cx.new(|_| false),
            self_is_admin_error: cx.new(|_| None),
            person: KeyedRead::new(cx),
            invite_entries: cx.new(|_| Vec::new()),
            waiting_request: KeyedRead::new(cx),
            invites: HashMap::new(),
            library_admin_changes: KeyedRead::new(cx),
            page_admin_changes: KeyedRead::new(cx),
            error: cx.new(|_| None),
            people_error: cx.new(|_| None),
            add_device_error: cx.new(|_| None),
            add_device_status: cx.new(|_| None),
            add_device_face: cx.new(|_| AddDeviceFace::Code),
            members_reads: None,
            invites_read: None,
            is_shown: false,
            following: None,
        }
    }

    /// The people in the library with their profiles, or none before the first read.
    pub fn people(&self) -> &Entity<Option<BridgeMembersView>> {
        &self.people
    }

    pub fn self_is_admin(&self) -> &Entity<bool> {
        &self.self_is_admin
    }

    /// Why this device's person's membership couldn't be read, until its read answers again:
    /// `self_is_admin` keeps what it last answered beside it.
    pub fn self_is_admin_error(&self) -> &Entity<Option<BridgeError>> {
        &self.self_is_admin_error
    }

    /// This device's person's profile, none until they have one.
    pub fn self_profile<'a>(&self, cx: &'a App) -> Option<&'a BridgeProfile> {
        self.people.read(cx).as_ref()?.own.as_ref()?.profile.as_ref()
    }

    /// The person whose page is open, by their member id: no person once they have left the
    /// library.
    pub fn person(&self) -> &Entity<Option<Shown<String, Option<BridgeLibraryMember>>>> {
        self.person.shown()
    }

    /// What the read of the person with the member id `member_id` answered: none before it
    /// answers, so an answer about another person that arrives late is none too, and no person
    /// once they have left the library.
    pub fn shown_person<'a>(
        &self,
        member_id: &str,
        cx: &'a App,
    ) -> Option<Option<&'a BridgeLibraryMember>> {
        let shown = self.person.shown().read(cx).as_ref()?;
        (shown.key == member_id).then_some(shown.value.as_ref())
    }

    /// The rows of People's invites in the order they were made.
    pub fn invite_entries(&self) -> &Entity<Vec<BridgeInviteEntry>> {
        &self.invite_entries
    }

    /// The first open invite whose join request waits for a decision, other than those of the
    /// invites whose request the page closed.
    pub fn waiting_request(
        &self,
    ) -> &Entity<Option<Shown<BTreeSet<String>, Option<BridgeInvite>>>> {
        self.waiting_request.shown()
    }

    /// The open invite that the sheet `sheet` shows: no invite once it has ended. None once the
    /// sheet's read is hidden.
    pub fn invite(&self, sheet: EntityId) -> Option<&Entity<ShownInvite>> {
        self.invites.get(&sheet).map(KeyedRead::shown)
    }

    /// Why the invite of the sheet `sheet` couldn't be read, until its read answers again: `invite` keeps what
    /// it last answered beside it.
    pub fn invite_error(
        &self,
        sheet: EntityId,
    ) -> Option<&Entity<Option<Shown<String, BridgeError>>>> {
        self.invites.get(&sheet).map(KeyedRead::error)
    }

    pub fn error(&self) -> &Entity<Option<BridgeError>> {
        &self.error
    }

    /// Why the people couldn't be read, until their read answers again: `people` keeps what it
    /// last answered beside it.
    pub fn people_error(&self) -> &Entity<Option<BridgeError>> {
        &self.people_error
    }

    /// Why the status of the pairing `follow_add_device` follows couldn't be read, until its read
    /// answers again.
    pub fn add_device_error(&self) -> &Entity<Option<BridgeError>> {
        &self.add_device_error
    }

    /// Where the pairing `follow_add_device` follows is, none until it reports.
    pub fn add_device_status(&self) -> &Entity<Option<BridgeAddDeviceStatus>> {
        &self.add_device_status
    }

    /// What Add device shows of that status: the code until it reports. It changes only when what a
    /// view shows does.
    pub fn add_device_face(&self) -> &Entity<AddDeviceFace> {
        &self.add_device_face
    }

    /// Read whether this device's person is an admin, and the people, for as long as the library
    /// is open.
    pub fn start(&mut self, cx: &Context<Self>) {
        self.subscribe_members(cx);
    }

    /// Read again after a read failed: each running read of the membership, the people, the
    /// invites, what a page asked for by key and each open sheet's invite is replaced, and the
    /// failure is cleared until a read fails again.
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        write(&self.error, None, cx);
        self.subscribe_members(cx);
        if self.invites_read.is_some() {
            self.subscribe_invites(cx);
        }
        if let Some(member_id) = self.person.take_key() {
            self.show_person(member_id, cx);
        }
        if let Some(closed) = self.waiting_request.take_key() {
            self.show_waiting_request(closed, cx);
        }
        let invites: Vec<_> = self
            .invites
            .iter_mut()
            .filter_map(|(sheet, read)| Some((*sheet, read.take_key()?)))
            .collect();
        for (sheet, invite_id) in invites {
            self.show_invite(sheet, invite_id, cx);
        }
        let places = [self.library_admin_changes.take_key(), self.page_admin_changes.take_key()];
        for place in places.into_iter().flatten() {
            self.show_admin_changes(place, cx);
        }
    }

    /// Read the invites while a screen shows them.
    pub fn show(&mut self, cx: &Context<Self>) {
        self.is_shown = true;
        if self.invites_read.is_none() {
            self.subscribe_invites(cx);
        }
    }

    /// Stop reading the invites and the page's admin changes while another screen covers People or
    /// a person's page. What they read stays, for the uncovered screen to show until its new reads
    /// answer.
    pub fn cover(&mut self) {
        self.is_shown = true;
        self.invites_read = None;
        drop(self.page_admin_changes.stop());
    }

    /// End what `show` reads, once no screen shows it. What it read goes with it, so the next
    /// screen starts from its own read.
    pub fn hide(&mut self, cx: &mut Context<Self>) {
        if !self.is_shown {
            return;
        }
        self.is_shown = false;
        self.hide_person(cx);
        self.hide_waiting_request(cx);
        self.invites_read = None;
        write(&self.invite_entries, Vec::new(), cx);
        drop(self.library_admin_changes.hide(cx));
        drop(self.page_admin_changes.hide(cx));
        write(&self.error, None, cx);
    }

    /// Read the person with the member id `member_id` while their page shows.
    pub fn show_person(&mut self, member_id: String, cx: &mut Context<Self>) {
        let reads = self.reads.clone();
        self.show_keyed(
            |store| &mut store.person,
            member_id,
            move |id| reads.member(id.clone()),
            Self::fail_read,
            cx,
        );
    }

    pub fn hide_person(&mut self, cx: &mut Context<Self>) {
        drop(self.person.hide(cx));
    }

    /// Read the first waiting join request other than those of the invites in `closed`, replacing
    /// the read of an earlier `closed`.
    pub fn show_waiting_request(&mut self, closed: BTreeSet<String>, cx: &mut Context<Self>) {
        let reads = self.reads.clone();
        self.show_keyed(
            |store| &mut store.waiting_request,
            closed,
            move |closed| reads.waiting_join_request(closed.iter().cloned().collect()),
            Self::fail_read,
            cx,
        );
    }

    pub fn hide_waiting_request(&mut self, cx: &mut Context<Self>) {
        drop(self.waiting_request.hide(cx));
    }

    /// The admin changes that show in `place` as their read returned them; none before the read
    /// returns.
    pub fn admin_changes<'a>(
        &self,
        place: &BridgeAdminChangePlace,
        cx: &'a App,
    ) -> Option<&'a BridgeAdminChanges> {
        let shown = self.admin_changes_shown(place).read(cx).as_ref()?;
        (shown.key == *place).then_some(&shown.value)
    }

    /// What the read of the admin changes that show in `place` answered last: the library's own
    /// read, or the read of the page of People and devices that is open.
    pub fn admin_changes_shown(
        &self,
        place: &BridgeAdminChangePlace,
    ) -> &Entity<Option<Shown<BridgeAdminChangePlace, BridgeAdminChanges>>> {
        self.admin_changes_answers(place).0
    }

    /// Why the admin changes that show in `place` couldn't be read, until their read answers
    /// again.
    pub fn admin_changes_error<'a>(
        &self,
        place: &BridgeAdminChangePlace,
        cx: &'a App,
    ) -> Option<&'a BridgeError> {
        let failed = self.admin_changes_error_shown(place).read(cx).as_ref()?;
        (failed.key == *place).then_some(&failed.value)
    }

    /// Why the read of the admin changes that show in `place` failed last, as
    /// [`Self::admin_changes_shown`] is for what it answered.
    pub fn admin_changes_error_shown(
        &self,
        place: &BridgeAdminChangePlace,
    ) -> &Entity<Option<Shown<BridgeAdminChangePlace, BridgeError>>> {
        self.admin_changes_answers(place).1
    }

    /// Read the admin changes that show in `place` while its page shows them. A failed read
    /// shows only there, in `admin_changes_error`.
    pub fn show_admin_changes(&mut self, place: BridgeAdminChangePlace, cx: &mut Context<Self>) {
        let reads = self.reads.clone();
        let slot = Self::admin_changes_slot(&place);
        self.show_keyed(
            slot,
            place,
            move |place| reads.admin_changes(place.clone()),
            |store, error, _| (store.log)(&error),
            cx,
        );
    }

    /// End the read of the admin changes that show in `place`. The read of another page of People
    /// and devices, which took its place, goes on.
    pub fn hide_admin_changes(&mut self, place: &BridgeAdminChangePlace, cx: &mut Context<Self>) {
        let read = Self::admin_changes_slot(place)(self);
        if read.key() == Some(place) {
            drop(read.hide(cx));
        }
    }

    /// The answers of the read of the admin changes that show in `place`.
    fn admin_changes_answers(&self, place: &BridgeAdminChangePlace) -> AdminChangesAnswers<'_> {
        let read = if matches!(place, BridgeAdminChangePlace::Library) {
            &self.library_admin_changes
        } else {
            &self.page_admin_changes
        };
        (read.shown(), read.error())
    }

    fn admin_changes_slot(
        place: &BridgeAdminChangePlace,
    ) -> fn(&mut Self) -> &mut AdminChangesRead {
        if matches!(place, BridgeAdminChangePlace::Library) {
            |store| &mut store.library_admin_changes
        } else {
            |store| &mut store.page_admin_changes
        }
    }

    /// Read the open invite with the id `invite_id` for the sheet `sheet`, until `hide_invite`
    /// ends that sheet's read. Returns what the read answers. Each sheet has its own read, so one
    /// that closes leaves the others following their invites.
    pub fn show_invite(
        &mut self,
        sheet: EntityId,
        invite_id: String,
        cx: &mut Context<Self>,
    ) -> Entity<ShownInvite> {
        let shown = self.invites.entry(sheet).or_insert_with(|| KeyedRead::new(cx)).shown().clone();
        let reads = self.reads.clone();
        self.show_keyed(
            move |store| store.invites.get_mut(&sheet).expect("a hidden read hands on no answer"),
            invite_id,
            move |id| reads.invite(id.clone()),
            Self::fail_read,
            cx,
        );
        shown
    }

    pub fn hide_invite(&mut self, sheet: EntityId, cx: &mut Context<Self>) {
        if let Some(mut read) = self.invites.remove(&sheet) {
            drop(read.hide(cx));
        }
    }

    /// Have this device sync every few seconds until the hold is dropped: an invite's sheet keeps
    /// it while it shows, so it hears of the invite's person soon after their request is sent.
    pub fn hold_invite_screen_sync(&self) -> R::InviteHold {
        self.reads.hold_invite_screen_sync()
    }

    /// Follow the pairing `pairing`, whose code Add Device's sheet shows, until
    /// `end_add_device` ends it.
    pub fn follow_add_device(&mut self, pairing: String, cx: &mut Context<Self>) {
        self.following = None;
        write(&self.add_device_error, None, cx);
        self.add_device_changed(None, cx);
        let source = match self.reads.follow_add_device(pairing.clone()) {
            Ok(source) => source,
            Err(error) => return self.show_failure(&self.add_device_error, error, cx),
        };
        let read = self.subscribe(
            source,
            |store, status, cx| {
                write(&store.add_device_error, None, cx);
                store.add_device_changed(Some(status), cx);
            },
            |store, error, cx| store.show_failure(&store.add_device_error, error, cx),
            cx,
        );
        self.following = Some((pairing, read));
    }

    /// End `pairing` with `end`, first stopping the read of its status if it is followed, so the
    /// sheet never shows the forgotten status that coven reports after the pairing ends, and keeps
    /// what it showed last. Ending a pairing is a write to this device's own database that needs no
    /// storage, so a failure is a bug: the sheet has closed, and the pairing's code stays live in
    /// coven until it expires.
    pub fn end_add_device(
        &mut self,
        pairing: &str,
        end: impl Future<Output = Result<(), BridgeError>> + 'static,
        cx: &App,
    ) {
        let followed = self.following.take_if(|(followed, _)| followed == pairing);
        let stopped = followed.map(|(_, mut read)| read.stop());
        let mut command = self.unanswered.command();
        let reporter = self.reporter.clone();
        cx.foreground_executor()
            .spawn(async move {
                let ended = command.run(async {
                    if let Some(stopped) = stopped {
                        stopped.wait().await;
                    }
                    end.await
                });
                match ended.await {
                    Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
                    Err(error) => {
                        let detail = format!("ending the pairing failed: {error:?}");
                        report_bug(reporter.as_ref(), "End adding a device", &detail, &detail);
                    }
                }
            })
            .detach();
    }

    /// Stop each read, for the library's close to wait on.
    pub fn stop(&mut self) -> Vec<SubscriptionEnd> {
        let mut ends = Vec::new();
        ends.extend(self.members_reads.take().into_iter().flatten().map(|mut read| read.stop()));
        ends.extend(self.invites_read.take().map(|mut read| read.stop()));
        ends.extend(self.following.take().map(|(_, mut read)| read.stop()));
        ends.push(self.person.stop());
        ends.push(self.waiting_request.stop());
        ends.extend(self.invites.values_mut().map(KeyedRead::stop));
        ends.push(self.library_admin_changes.stop());
        ends.push(self.page_admin_changes.stop());
        ends
    }

    fn subscribe_members(&mut self, cx: &Context<Self>) {
        self.members_reads = Some([
            self.subscribe(
                self.reads.members(),
                |store, membership, cx| {
                    write(&store.self_is_admin, membership.self_is_admin, cx);
                    write(&store.self_is_admin_error, None, cx);
                },
                |store, error, cx| {
                    write(&store.self_is_admin_error, Some(error.clone()), cx);
                    store.fail(error, cx);
                },
                cx,
            ),
            self.subscribe(
                self.reads.people(),
                |store, people, cx| {
                    write(&store.people, Some(people), cx);
                    write(&store.people_error, None, cx);
                },
                |store, error, cx| {
                    write(&store.people_error, Some(error.clone()), cx);
                    store.fail(error, cx);
                },
                cx,
            ),
        ]);
    }

    fn subscribe_invites(&mut self, cx: &Context<Self>) {
        self.invites_read = Some(self.subscribe(
            self.reads.invites(),
            |store, entries, cx| write(&store.invite_entries, entries, cx),
            |store, error, cx| store.fail(error, cx),
            cx,
        ));
    }

    /// The subscription that hands each value `source` pulls to `apply` and each failed read to
    /// `fail`.
    fn subscribe<V: 'static>(
        &self,
        source: Arc<PulledValues<V>>,
        apply: impl Fn(&mut Self, V, &mut Context<Self>) + 'static,
        fail: impl Fn(&mut Self, BridgeError, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> ScreenSubscription {
        let log = self.log.clone();
        let mut read = ScreenSubscription::default();
        read.start_with_context(
            source,
            &self.unanswered,
            cx,
            move |store, answer, cx| {
                match answer {
                    Ok(value) => apply(store, value, cx),
                    Err(error) => fail(store, error, cx),
                }
                // Each value is an entity of its own, which tells its own observers.
                Delivery::Unchanged
            },
            |_| {},
            move |error| log(&error),
        );
        read
    }

    fn fail_read(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        self.fail(error, cx);
    }

    /// Start the read of `key` in `slot`. A read that fails or could not start shows in the slot,
    /// and `failed` hears why.
    fn show_keyed<K: Clone + PartialEq + 'static, V: PartialEq + 'static>(
        &mut self,
        slot: impl Fn(&mut Self) -> &mut KeyedRead<K, V> + Copy + 'static,
        key: K,
        open: impl FnOnce(&K) -> Result<Arc<PulledValues<V>>, BridgeError>,
        failed: fn(&mut Self, BridgeError, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        let unanswered = self.unanswered.clone();
        let log = self.log.clone();
        let asked = key.clone();
        let started =
            slot(self).show(key, open, &unanswered, cx, slot, failed, move |error| log(&error));
        if let Err(error) = started {
            slot(self).fail(asked, error.clone(), cx);
            failed(self, error, cx);
        }
    }

    fn add_device_changed(&self, status: Option<BridgeAddDeviceStatus>, cx: &mut App) {
        let face = status.as_ref().map_or(AddDeviceFace::Code, AddDeviceFace::from);
        write(&self.add_device_face, face, cx);
        self.add_device_status.update(cx, |shown, cx| {
            *shown = status;
            cx.notify();
        });
    }

    fn fail(&self, error: BridgeError, cx: &mut App) {
        self.show_failure(&self.error, error, cx);
    }

    /// Log a failed read, and show it in `shown`.
    fn show_failure(&self, shown: &Entity<Option<BridgeError>>, error: BridgeError, cx: &mut App) {
        (self.log)(&error);
        // A cancelled read shows nothing.
        if !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
            write(shown, Some(error), cx);
        }
    }
}
