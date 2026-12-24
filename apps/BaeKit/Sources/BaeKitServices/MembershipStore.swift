import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("MembershipStore")

/// The store's members joined with their profiles, the invites this device
/// has open and the admin changes it asked for. The store reads whether this
/// device's person is an admin, and core's joined list of the people (this
/// device's person, the others and their counts), for as long as the library
/// is open, from `start()`: the menu bar always shows Rename Library, which
/// it enables, and the title bar always shows the person's picture. The store reads the rest while
/// a screen shows it, from `show()` to `hide()`: it subscribes to the
/// requested profile and the invites. A person's page reads that person by
/// member id, and each place that shows admin changes reads its own changes
/// by the place.
@MainActor
@Observable
public final class MembershipStore {
    /// The people in the library with their profiles: this device's person,
    /// the others and how many people and devices there are, or nil before
    /// the first read.
    public private(set) var people: BridgeMembersView?
    /// The person whose page is open, by their member id: no person once
    /// they have left the library.
    public let person = KeyedRead<String, BridgeLibraryMember?>()
    public private(set) var selfIsAdmin = false
    /// This device's person's profile, nil until they have one.
    public var selfProfile: BridgeProfile? { people?.own?.profile }
    /// The rows of People's invites in the order they were made: this
    /// device's open invites, each with its request once it arrives, and the
    /// invites a sharing refusal ended, until the person dismisses them.
    public private(set) var inviteEntries: [BridgeInviteEntry] = []
    /// The first open invite whose join request waits for a decision,
    /// other than those of the invites whose request the page closed, while
    /// the page reads it: no invite while none waits.
    public let waitingRequest = KeyedRead<Set<String>, BridgeInvite?>()
    /// The admin changes this device asked for that show with the library's
    /// name, each until the person dismisses its outcome.
    private let libraryAdminChanges =
        KeyedRead<BridgeAdminChangePlace, BridgeAdminChanges>()
    /// The admin changes that show on the page of People and devices that is
    /// open: People, or one person's page.
    private let pageAdminChanges =
        KeyedRead<BridgeAdminChangePlace, BridgeAdminChanges>()
    /// Why a read failed, until that read answers again. A failed read of a
    /// pairing's status is `addDeviceFace`'s instead, which Add Device's
    /// sheet shows.
    public var error: DisplayError? {
        failures.first
            ?? person.failure ?? waitingRequest.failure
            ?? inviteCodeFailures.values.first
            ?? libraryAdminChanges.failure ?? pageAdminChanges.failure
    }
    /// The reads with no key that can fail; each read by key keeps its own
    /// failure.
    private enum Read: CaseIterable {
        case members
        case people
        case invites
    }
    private let failures = ReadFailures<Read>(logger: logger)
    /// Where the pairing `followAddDevice` follows is, nil until it reports.
    /// A view reads `addDeviceFace`, so it runs again only when what it
    /// shows changes.
    public private(set) var addDeviceStatus: BridgeAddDeviceStatus?
    /// Why the last read of that status failed, nil when it answered.
    private var addDeviceReadFailure: DisplayError?
    /// What Add device shows of that status and that failure. It changes only
    /// when what a view shows does.
    public private(set) var addDeviceFace = AddDeviceFace.code

    /// Starts the membership and people subscriptions, returning what keeps
    /// each running.
    private let subscribeMembers: @MainActor (MembershipStore) -> [AnyObject]
    /// Starts the requested profile, admin change and invite subscriptions a
    /// screen shows, returning what keeps each running.
    private let subscribeShown: @MainActor (MembershipStore) -> [AnyObject]
    /// Starts the subscription to the person with the member id.
    private let subscribeMember: Subscribe<String, BridgeLibraryMember?>
    /// Starts the subscription to the first waiting join request other than
    /// those of the invites with the ids.
    private let subscribeWaitingRequest: Subscribe<Set<String>, BridgeInvite?>
    /// Starts the subscription to the admin changes that show in the place.
    private let subscribeAdminChanges:
        Subscribe<BridgeAdminChangePlace, BridgeAdminChanges>
    /// Starts the subscription to the open invite with the id.
    private let subscribeInvite: Subscribe<String, BridgeInvite?>
    /// Starts the pull of a pairing's status, handing each value to the
    /// closure; the subscription runs until the closure it returns stops it.
    private let followAddDeviceStatus:
        @MainActor (
            String,
            @escaping @MainActor (BridgeAddDeviceStatus) -> Void,
            @escaping @MainActor (any Error) -> Void
        ) throws -> @MainActor () -> Void
    /// Asks this device to sync every few seconds, returning what ends the
    /// request.
    private let holdFrequentSync: @MainActor () -> () -> Void
    /// The invite codes that show, each with what ends its request to sync
    /// often.
    @ObservationIgnored
    private var openCodes:
        [ObjectIdentifier: (
            code: ShownInviteCode, releaseSync: () -> Void
        )] = [:]
    /// Why the reads of those codes failed, each until its read answers
    /// again or its code closes.
    private var inviteCodeFailures: [ObjectIdentifier: DisplayError] = [:]
    @ObservationIgnored
    private var membersSubscriptions: [AnyObject]?
    /// What a screen showing the people reads, while one does.
    @ObservationIgnored
    private var shownSubscriptions: [AnyObject]?
    /// Whether a screen of People and devices is open, from `show` to `hide`,
    /// whether or not another screen covers what reads.
    @ObservationIgnored
    private var isShown = false

    private let bugReporter: any BridgeBugReporter

    private init(
        bugReporter: any BridgeBugReporter,
        subscribeMembers:
            @escaping @MainActor (MembershipStore) -> [AnyObject],
        subscribeShown: @escaping @MainActor (MembershipStore) -> [AnyObject],
        subscribeMember: @escaping Subscribe<String, BridgeLibraryMember?>,
        subscribeWaitingRequest:
            @escaping Subscribe<Set<String>, BridgeInvite?>,
        subscribeAdminChanges:
            @escaping Subscribe<BridgeAdminChangePlace, BridgeAdminChanges>,
        subscribeInvite: @escaping Subscribe<String, BridgeInvite?>,
        followAddDeviceStatus:
            @escaping @MainActor (
                String,
                @escaping @MainActor (BridgeAddDeviceStatus) -> Void,
                @escaping @MainActor (any Error) -> Void
            ) throws -> @MainActor () -> Void,
        holdFrequentSync: @escaping @MainActor () -> () -> Void
    ) {
        self.bugReporter = bugReporter
        self.holdFrequentSync = holdFrequentSync
        self.subscribeMembers = subscribeMembers
        self.subscribeShown = subscribeShown
        self.subscribeMember = subscribeMember
        self.subscribeWaitingRequest = subscribeWaitingRequest
        self.subscribeInvite = subscribeInvite
        self.subscribeAdminChanges = subscribeAdminChanges
        self.followAddDeviceStatus = followAddDeviceStatus
    }

    /// Read whether this device's person is an admin, and the people, for
    /// as long as the library is open.
    public func start() {
        precondition(membersSubscriptions == nil, "membership subscribed twice")
        membersSubscriptions = subscribeMembers(self)
    }

    /// Read the people and the rest again after a read failed: each running
    /// subscription is replaced by a new one. A failure shows until its new
    /// read answers.
    public func retry() {
        membersSubscriptions = subscribeMembers(self)
        if shownSubscriptions != nil {
            shownSubscriptions = subscribeShown(self)
        }
        readAgain(person, subscribeMember)
        readAgain(waitingRequest, subscribeWaitingRequest)
        for (code, _) in openCodes.values {
            readAgain(code.read, subscribeRead(of: code))
        }
        readAgain(libraryAdminChanges, subscribeAdminChanges)
        readAgain(pageAdminChanges, subscribeAdminChanges)
    }

    /// Read the invites and admin changes while a screen shows them.
    public func show() {
        isShown = true
        guard shownSubscriptions == nil else { return }
        shownSubscriptions = subscribeShown(self)
    }

    /// Stop reading the invites and the page's admin changes while another
    /// screen covers People or a person's page. What they read stays, for the
    /// uncovered screen to show until its new reads answer.
    public func cover() {
        isShown = true
        shownSubscriptions = nil
        pageAdminChanges.stop()
    }

    /// Read the person with the member id `memberId` while their page shows.
    public func showPerson(_ memberId: String) {
        show(person, memberId, subscribeMember)
    }

    /// End what `showPerson` reads, once no person's page shows.
    public func hidePerson() {
        person.hide()
    }

    /// Read the first waiting join request other than those of the invites
    /// in `closed`, replacing the read of an earlier `closed`.
    public func showWaitingRequest(closed: Set<String>) {
        show(waitingRequest, closed, subscribeWaitingRequest)
    }

    /// End what `showWaitingRequest` reads, once the page closes.
    public func hideWaitingRequest() {
        waitingRequest.hide()
    }

    /// End what `show` reads, once no screen shows it. What it read goes
    /// with it, so the next screen starts from its own read.
    public func hide() {
        guard isShown else { return }
        isShown = false
        hidePerson()
        hideWaitingRequest()
        shownSubscriptions = nil
        inviteEntries = []
        libraryAdminChanges.hide()
        pageAdminChanges.hide()
        failures.answered(.invites)
    }

    private func addDeviceChanged(_ status: BridgeAddDeviceStatus?) {
        addDeviceStatus = status
        addDeviceReadFailure = nil
        updateAddDeviceFace()
    }

    /// A read of the pairing's status failed, or could not start.
    private func addDeviceReadFailed(_ error: any Error) {
        log(error)
        // A cancellation has no line to show.
        guard let shown = DisplayError(error) else { return }
        addDeviceReadFailure = shown
        updateAddDeviceFace()
    }

    private func updateAddDeviceFace() {
        let face = AddDeviceFace(
            status: addDeviceStatus,
            readFailure: addDeviceReadFailure
        )
        if face != addDeviceFace { addDeviceFace = face }
    }

    private func membersChanged(_ membership: BridgeMembership) {
        selfIsAdmin = membership.selfIsAdmin
        failures.answered(.members)
    }

    private func peopleChanged(_ people: BridgeMembersView) {
        self.people = people
        failures.answered(.people)
    }

    private func invitesChanged(_ entries: [BridgeInviteEntry]) {
        inviteEntries = entries
        failures.answered(.invites)
    }

    /// Follow the pairing `pairing` until the calling task is cancelled, then
    /// stop following it and end it with `end`: Add Device's sheet runs it
    /// while it shows the pairing's code. The store stops reading the
    /// pairing's status before it calls `end`, so the sheet never shows the
    /// forgotten status that coven reports after the pairing ends, and keeps
    /// what it showed last.
    public func followAddDevice(
        _ pairing: String,
        endingWith end: @escaping @Sendable (String) async throws -> Void,
        counting commandCount: UnansweredCount?
    ) async {
        addDeviceChanged(nil)
        var stop: (@MainActor () -> Void)?
        do {
            stop = try followAddDeviceStatus(
                pairing,
                { [weak self] status in
                    self?.addDeviceChanged(status)
                },
                { [weak self] error in
                    self?.addDeviceReadFailed(error)
                }
            )
        }
        catch {
            addDeviceReadFailed(error)
        }
        let ending = await UnansweredCommand.atCancellation(
            counting: commandCount
        )
        stop?()
        let bugReporter = bugReporter
        Task {
            await ending.run {
                await endAddDevice(
                    pairing,
                    with: end,
                    reportingTo: bugReporter
                )
            }
        }
    }

    /// End `pairing`, which nothing follows, through `end`, and report a
    /// failure as a bug, as the end of a followed pairing does.
    public func end(
        addDevice pairing: String,
        with end: @escaping @Sendable (String) async throws -> Void
    ) async {
        await endAddDevice(pairing, with: end, reportingTo: bugReporter)
    }

    /// Start `read` of `key` through `subscribe`. A read that fails, or could
    /// not start, keeps its failure.
    private func show<Key, Value>(
        _ read: KeyedRead<Key, Value>,
        _ key: Key,
        _ subscribe: Subscribe<Key, Value>
    ) {
        do {
            try read.show(key) { apply, fail in
                try subscribe(key, apply) { [weak self] error in
                    self?.log(error)
                    fail(error)
                }
            }
        }
        catch {
            log(error)
            read.fail(error, reading: key)
        }
    }

    /// Replace the subscription of `read` with a new one, while a screen asks
    /// for a key of it.
    private func readAgain<Key, Value>(
        _ read: KeyedRead<Key, Value>,
        _ subscribe: Subscribe<Key, Value>
    ) {
        guard let key = read.key else { return }
        read.stop()
        show(read, key, subscribe)
    }

    private func log(_ error: any Error) {
        logger.error("membership read failed: \(String(reflecting: error))")
    }
}

extension MembershipStore {
    public convenience init(
        handle: AppHandle,
        unanswered: UnansweredCount?,
        bugReporter: any BridgeBugReporter
    ) {
        self.init(
            bugReporter: bugReporter,
            subscribeMembers: { store in
                Self.followMembers(handle, unanswered: unanswered, store: store)
            },
            subscribeShown: { store in
                Self.followShown(handle, unanswered: unanswered, store: store)
            },
            subscribeMember: { memberId, apply, fail in
                ScreenSubscription(
                    try handle.settings().subscribeMember(member: memberId),
                    unanswered: unanswered,
                    onValue: apply,
                    onError: fail
                )
            },
            subscribeWaitingRequest: { closed, apply, fail in
                ScreenSubscription(
                    try handle.settings()
                        .subscribeWaitingJoinRequest(
                            closed: Array(closed)
                        ),
                    unanswered: unanswered,
                    onValue: apply,
                    onError: fail
                )
            },
            subscribeAdminChanges: { place, apply, fail in
                ScreenSubscription(
                    try handle.settings().subscribeAdminChanges(place: place),
                    unanswered: unanswered,
                    onValue: apply,
                    onError: fail
                )
            },
            subscribeInvite: { inviteId, apply, fail in
                ScreenSubscription(
                    try handle.settings().subscribeInvite(invite: inviteId),
                    unanswered: unanswered,
                    onValue: apply,
                    onError: fail
                )
            },
            followAddDeviceStatus: { pairing, apply, fail in
                let subscription = ScreenSubscription(
                    try handle.settings().followAddDevice(pairing: pairing),
                    unanswered: unanswered,
                    onValue: apply,
                    onError: fail
                )
                return { subscription.stop() }
            },
            holdFrequentSync: {
                let hold = handle.settings().holdInviteScreenSync()
                return { hold.release() }
            }
        )
    }

    /// The subscriptions to what a screen showing the people reads, which
    /// hand each value to `store`.
    private static func followMembers(
        _ handle: AppHandle,
        unanswered: UnansweredCount?,
        store: MembershipStore
    ) -> [AnyObject] {
        [
            ScreenSubscription(
                handle.settings().subscribeMembers(),
                unanswered: unanswered,
                onValue: { [weak store] membership in
                    store?.membersChanged(membership)
                },
                onError: { [weak store] error in
                    store?.failures.fail(error, in: .members)
                }
            ),
            ScreenSubscription(
                handle.settings().subscribeMembersView(),
                unanswered: unanswered,
                onValue: { [weak store] people in
                    store?.peopleChanged(people)
                },
                onError: { [weak store] error in
                    store?.failures.fail(error, in: .people)
                }
            ),
        ]
    }

    private static func followShown(
        _ handle: AppHandle,
        unanswered: UnansweredCount?,
        store: MembershipStore
    ) -> [AnyObject] {
        [
            ScreenSubscription(
                handle.settings().subscribeInvites(),
                unanswered: unanswered,
                onValue: { [weak store] entries in
                    store?.invitesChanged(entries)
                },
                onError: { [weak store] error in
                    store?.failures.fail(error, in: .invites)
                }
            )
        ]
    }

    /// The read of the admin changes that show in `place`: the library's own
    /// read, or the read of the page of People and devices that is open.
    private func adminChangesRead(
        _ place: BridgeAdminChangePlace
    ) -> KeyedRead<BridgeAdminChangePlace, BridgeAdminChanges> {
        place == .library ? libraryAdminChanges : pageAdminChanges
    }

    /// The admin changes that show in `place` as its read returned them;
    /// nil before the read returns.
    public func adminChanges(
        at place: BridgeAdminChangePlace
    ) -> BridgeAdminChanges? {
        guard let shown = adminChangesRead(place).shown, shown.key == place
        else { return nil }
        return shown.value
    }

    /// Read the admin changes that show in `place` while its page shows them.
    public func showAdminChanges(at place: BridgeAdminChangePlace) {
        show(adminChangesRead(place), place, subscribeAdminChanges)
    }

    /// End the read of the admin changes that show in `place`, once its page
    /// closes.
    public func hideAdminChanges(at place: BridgeAdminChangePlace) {
        adminChangesRead(place).hide()
    }

    /// Read the open invite with the id `inviteId` for `code` while its
    /// sheet shows, and have this device sync every few seconds meanwhile, so
    /// it hears of the invite's person soon after their request is sent.
    func open(_ code: ShownInviteCode, reading inviteId: String) {
        let id = ObjectIdentifier(code)
        if openCodes[id] == nil {
            openCodes[id] = (code, holdFrequentSync())
        }
        // What an ended read returned was for the sheet that closed.
        if code.read.key == nil { code.read.hide() }
        show(code.read, inviteId, subscribeRead(of: code))
        noteFailure(of: code)
    }

    /// End what `open` reads and asks for, once the code's sheet closes. What
    /// the read returned stays until the code next opens, so the sheet keeps
    /// its words as it slides away.
    func close(_ code: ShownInviteCode) {
        guard let open = openCodes.removeValue(forKey: ObjectIdentifier(code))
        else { return }
        open.releaseSync()
        code.read.close()
        noteFailure(of: code)
    }

    /// The subscription to the invite that `code` reads, whose failure
    /// `error` shows.
    private func subscribeRead(
        of code: ShownInviteCode
    ) -> Subscribe<String, BridgeInvite?> {
        { inviteId, apply, fail in
            try self.subscribeInvite(
                inviteId,
                { [weak self, weak code] invite in
                    apply(invite)
                    if let code { self?.noteFailure(of: code) }
                },
                { [weak self, weak code] error in
                    fail(error)
                    if let code { self?.noteFailure(of: code) }
                }
            )
        }
    }

    /// Have `error` show why the read of `code` failed, while it has. It
    /// writes only what changes: a write that changes nothing would still run
    /// each view that reads `error`.
    private func noteFailure(of code: ShownInviteCode) {
        let id = ObjectIdentifier(code)
        let failure = code.read.failure
        if inviteCodeFailures[id] != failure {
            inviteCodeFailures[id] = failure
        }
    }

    #if DEBUG
        /// A store showing `invites` and `refusedInvites` and `people` from the
        /// start, with no subscriptions; a page reading a place's admin
        /// changes finds that place's in `adminChanges`, and following a
        /// pairing finds `addDeviceStatus`.
        public static func stub(
            people: BridgeMembersView,
            selfIsAdmin: Bool,
            invites: [BridgeInvite] = [],
            refusedInvites: [BridgeRefusedInvite] = [],
            adminChanges: [BridgeAdminChangePlace: [BridgeAdminChange]] = [:],
            addDeviceStatus: BridgeAddDeviceStatus? = nil
        ) -> MembershipStore {
            let store = MembershipStore(
                bugReporter: CoreBugReporter(),
                subscribeMembers: { _ in [] },
                subscribeShown: { _ in [] },
                subscribeMember: { memberId, apply, _ in
                    apply(
                        ([people.own].compactMap { $0 } + people.others)
                            .first { $0.membership.id == memberId }
                    )
                    return NSObject()
                },
                subscribeWaitingRequest: { _, _, _ in NSObject() },
                subscribeAdminChanges: { place, apply, _ in
                    // Core answers whether there is a change; the stub
                    // states it for its fixture.
                    let changes = adminChanges[place] ?? []
                    apply(
                        BridgeAdminChanges(
                            changes: changes,
                            any: !changes.isEmpty
                        )
                    )
                    return NSObject()
                },
                subscribeInvite: { inviteId, apply, _ in
                    apply(invites.first { $0.id == inviteId })
                    return NSObject()
                },
                followAddDeviceStatus: { _, apply, _ in
                    if let addDeviceStatus { apply(addDeviceStatus) }
                    return {}
                },
                holdFrequentSync: { {} }
            )
            store.selfIsAdmin = selfIsAdmin
            store.people = people
            store.inviteEntries =
                invites.map { .open(invite: $0) }
                + refusedInvites.map { .refused(refused: $0) }
            return store
        }
    #endif
}

/// Starts the subscription of a read by key: it hands each value it pulls
/// to the first closure and each failed read to the second, and returns what
/// keeps it running.
typealias Subscribe<Key, Value> =
    @MainActor (
        Key,
        _ apply: @escaping @MainActor @Sendable (Value) -> Void,
        _ fail: @escaping @MainActor @Sendable (any Error) -> Void
    ) throws -> AnyObject

extension BridgeInviteEntry {
    /// What identifies the row among People's invites.
    public var rowId: String {
        switch self {
        case .open(let invite): invite.id
        case .refused(let refused): "refused-\(refused.operation)"
        }
    }

    /// The invite a sharing refusal ended, if this row is one.
    public var refusedInvite: BridgeRefusedInvite? {
        if case .refused(let refused) = self {
            refused
        }
        else {
            nil
        }
    }
}

/// What Add Device's sheet shows of a pairing's status, as plain values.
public enum AddDeviceFace: Equatable, Sendable {
    /// The code to scan or type: no request has come.
    case code
    /// A new device asks to be added, showing `confirmation`.
    case request(deviceName: String, confirmation: String)
    /// The approved device is on its way in.
    case adding(name: String)
    /// The device is in.
    case added(name: String)
    /// The person declined the request: the sheet closes.
    case declined
    /// The code's time passed with no device added: the sheet says so.
    case expired
    /// coven refused the request, so no device was added: the sheet says so.
    case refused
    /// coven no longer holds the pairing: the sheet says its code has ended,
    /// as for an expired one.
    case forgotten
    /// The pairing's status can't be read, so the sheet can't follow it: it
    /// says why, until a read of the status answers.
    case unreadable(DisplayError)

    /// What the sheet shows for the last `status` a read gave, nil before the
    /// first, and for `readFailure`, why the read since then failed. The
    /// failure takes the place of each step a later status can move on from.
    init(status: BridgeAddDeviceStatus?, readFailure: DisplayError?) {
        let face = status?.face ?? .code
        guard let readFailure else {
            self = face
            return
        }
        switch face {
        case .code, .request, .adding, .unreadable:
            self = .unreadable(readFailure)
        case .added, .declined, .expired, .refused, .forgotten:
            self = face
        }
    }
}

/// End the pairing `pairing` with `end`. Ending a pairing is a write to this
/// device's own database that needs no storage, so a failure is a bug: the
/// sheet has closed, and the pairing's code stays live in coven until it
/// expires.
private func endAddDevice(
    _ pairing: String,
    with end: @Sendable (String) async throws -> Void,
    reportingTo bugReporter: any BridgeBugReporter
) async {
    do { try await end(pairing) }
    catch {
        let detail = "ending the pairing failed: \(String(reflecting: error))"
        logger.error("\(detail)")
        bugReporter.report(
            operation: "MembershipStore.endAddDevice",
            detail: detail
        )
    }
}

extension BridgeAddDeviceStatus {
    /// What the sheet shows for this status.
    public var face: AddDeviceFace {
        switch self {
        case .waiting(let request?):
            let info = request.info()
            return .request(
                deviceName: info.deviceName,
                confirmation: info.confirmation
            )
        case .waiting(nil): return .code
        case .approved(let name): return .adding(name: name)
        case .ended(.added(let name)): return .added(name: name)
        case .ended(.declined): return .declined
        case .ended(.expired): return .expired
        case .ended(.refused): return .refused
        case .forgotten: return .forgotten
        }
    }
}

extension UnansweredCommand {
    /// Suspends until the current task is cancelled, and returns a command
    /// that counts from the cancel: for a task that a press cancels and that
    /// then sends core a call.
    fileprivate static func atCancellation(
        counting unanswered: UnansweredCount?
    ) async -> UnansweredCommand {
        let asked = OSAllocatedUnfairLock<UnansweredCommand?>(initialState: nil)
        await withTaskCancellationHandler {
            await Task.untilCancelled()
        } onCancel: {
            asked.withLock { $0 = .pressed(counting: unanswered) }
        }
        // A cancel from another thread can wake this task before it runs the
        // handler above, and the command then counts from here.
        return asked.withLock { $0 } ?? .pressed(counting: unanswered)
    }
}
