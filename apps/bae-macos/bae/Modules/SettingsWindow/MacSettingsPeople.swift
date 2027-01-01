import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("MacSettingsPeople")

/// The library's people and devices, on pages of their own. The first page has
/// You (name, role, listening history, devices) and People, one row for each
/// other person, with the invites this device has open; an admin's person row
/// opens that person's page (their role, removing them, their devices), and a
/// member's opens nothing. Your devices lists this person's devices, with Add
/// device… under the box. Admins invite people, change roles and remove
/// people; each person adds and removes their own devices, and an admin can
/// remove anyone's. An invite's request opens a sheet to approve or decline
/// it.
struct MacSettingsPeople: View {
    @CountsBody(MacSettingsPeople.self)
    private var countsBody

    /// The pages open over the Library page, which Back takes this page off.
    /// A binding and not a closure, which SwiftUI would count as changed on
    /// each run of the Library page's body and run this page again.
    @Binding
    private var path: [MacSettingsLibrary.Page]

    @Environment(MembershipStore.self)
    private var store
    @Environment(Sync.self)
    private var sync
    @Environment(UiStore.self)
    private var uiStore
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.commandCount)
    private var commandCount

    enum Subpage: Equatable {
        case people
        case person(memberId: String)
        case devices
    }

    @State
    private var subpage: Subpage
    @State
    private var renaming = false
    @State
    private var inviteSheet: InviteSheet?
    /// The code of the invite sheet. The page has it, so the page ends it as
    /// the sheet is dismissed.
    @State
    private var inviteCode = ShownInviteCode()
    /// Invites whose request sheet the person closed; the invite's row
    /// opens it again.
    @State
    private var closedRequests: Set<String> = []
    @State
    private var showAddDevice = false
    /// The pairing of the Add a device sheet. The page has it, so the page
    /// ends it as the sheet is dismissed.
    @State
    private var pairing = AddDevicePairing()
    @State
    private var removal: Removal?
    @State
    private var task: Task<Void, Never>?
    @State
    private var actionError: DisplayError?
    @State
    private var presence = ScreenPresence()

    private enum Removal {
        case person(BridgeMember, name: String)
        case device(BridgeActiveDevice)
    }

    init(
        path: Binding<[MacSettingsLibrary.Page]>,
        subpage: Subpage = .people
    ) {
        _path = path
        _subpage = State(initialValue: subpage)
    }

    var body: some View {
        VStack(spacing: 0) {
            MacPageHeading(
                title: Text(verbatim: title),
                back: .init(title: backTitle, action: backAction)
            )
            .placedInPane()
            // With no people read, the failure is all the page has to show.
            if store.people == nil, let error = store.error {
                MacNotice(
                    error: error,
                    look: .centered,
                    action: error.retryAction(perform: store.retry)
                )
                .frame(maxHeight: .infinity)
            }
            else {
                Form {
                    MembershipFailureSection()
                    if let actionError {
                        MacSection { MacNotice(error: actionError) }
                    }
                    switch shown {
                    case .people:
                        AdminChangesSection(place: .members)
                        youSection
                        peopleSection
                    case .person(let memberId):
                        if let person = person(memberId) {
                            personSections(person)
                        }
                    case .devices:
                        if let me = selfPerson {
                            devicesSections(me)
                        }
                    }
                }
                .formStyle(.settings)
            }
        }
        // The page's heading has its own back button, for the pages inside
        // it too, so the stack's is hidden.
        .navigationBarBackButtonHidden(true)
        // The person is read for the page the person opened, so `shown` knows
        // when they have left; the admin changes are those of the page that
        // shows.
        .readOnChange(of: subpage, initial: true) { _, page in
            if case .person(let memberId) = page {
                store.showPerson(memberId)
            }
            else {
                store.hidePerson()
            }
        }
        .readOnChange(of: shown, initial: true) { old, page in
            if old != page, let place = Self.adminChangePlace(old) {
                store.hideAdminChanges(at: place)
            }
            if let place = Self.adminChangePlace(page) {
                store.showAdminChanges(at: place)
            }
        }
        .readOnChange(of: closedRequests, initial: true) { _, closed in
            store.showWaitingRequest(closed: closed)
        }
        .onDisappear {
            pairing.close()
            inviteCode.close()
            store.hidePerson()
            store.hideWaitingRequest()
            if let place = Self.adminChangePlace(subpage) {
                store.hideAdminChanges(at: place)
            }
        }
        .sheet(isPresented: $renaming) {
            MacSettingsYourName(
                name: store.selfProfile?.name ?? "",
                isPresented: { renaming },
                onDismiss: { renaming = false }
            )
        }
        .sheet(item: $inviteSheet, onDismiss: inviteSheetDismissed) { sheet in
            switch sheet {
            case .form(let storage):
                MacSettingsInvite(
                    storage: storage,
                    isPresented: { inviteSheet?.id == sheet.id },
                    onCreated: { inviteSheet = .code(inviteId: $0) },
                    onDismiss: { inviteSheet = nil }
                )
            case .code(let inviteId):
                MacSettingsInviteCode(
                    inviteId: inviteId,
                    shownCode: inviteCode,
                    isPresented: { inviteSheet?.id == sheet.id },
                    onDismiss: { inviteSheet = nil }
                )
            }
        }
        .sheet(
            isPresented: Binding(
                get: { requestShown != nil },
                set: { shown in
                    if !shown, let invite = requestShown {
                        closedRequests.insert(invite.id)
                    }
                }
            )
        ) {
            if let invite = requestShown,
                let request = invite.requestToDecide
            {
                MacSettingsInviteRequest(
                    name: request.info().name,
                    confirmation: request.info().confirmation,
                    busy: task != nil,
                    error: actionError,
                    onApprove: { approve(invite) },
                    onDecline: { decline(invite) },
                    onClose: { closedRequests.insert(invite.id) }
                )
            }
        }
        .sheet(isPresented: $showAddDevice, onDismiss: { pairing.close() }) {
            MacSettingsAddDevice(
                pairing: pairing,
                onDismiss: { showAddDevice = false }
            )
        }
        .macAlert(item: $removal) { selected in
            let title: String
            let message: String
            switch selected {
            case .person(let member, let name):
                title = String(localized: "Remove \(name)?")
                let loses = String(
                    localized:
                        "They lose access to the library. Their private history and private playlists are deleted; what they shared stays."
                )
                message =
                    if let forgetLine = member.access?.forgetLine {
                        "\(loses)\n\n\(forgetLine)"
                    }
                    else {
                        loses
                    }
            case .device(let device):
                title = String(localized: "Remove \(device.name)?")
                message = String(
                    localized: "The device loses access to the library."
                )
            }
            return (
                MacAlertWords(title, message: message),
                [
                    MacAlertButton(
                        String(localized: "Remove"),
                        role: .destructive
                    ) {
                        remove(selected)
                    },
                    MacAlertButton(String(localized: "Cancel"), role: .cancel),
                ]
            )
        }
        .tracksPresence(presence)
        .countsLayout(countsBody)
    }
}

extension MacSettingsPeople {
    // MARK: - Pages

    /// The page to show: a person's page whose person has left the library
    /// falls back to the first page.
    private var shown: Subpage {
        if case .person(let memberId) = subpage,
            let read = store.person.shown, read.key == memberId,
            read.value == nil
        {
            return .people
        }
        return subpage
    }

    private var title: String {
        switch shown {
        case .people:
            String(localized: "People and devices")
        case .person(let memberId):
            person(memberId).map(displayName)
                ?? String(localized: "This person")
        case .devices:
            String(localized: "Your devices")
        }
    }

    private var backTitle: String {
        switch shown {
        case .people: String(localized: "Library")
        case .person, .devices: String(localized: "People and devices")
        }
    }

    /// Goes back from the page that shows. It captures what it reads and not
    /// the view, whose new `presence` object on each update would make the
    /// heading that holds the action draw again with nothing changed.
    private var backAction: () -> Void {
        let (shown, path, subpage) = (shown, $path, $subpage)
        return {
            switch shown {
            case .people: path.wrappedValue.removeLast()
            case .person, .devices: subpage.wrappedValue = .people
            }
        }
    }

    /// Returns the person whose page is open when the store's shown person
    /// has the member id this page holds.
    private func person(_ memberId: String) -> BridgeLibraryMember? {
        guard let shown = store.person.shown, shown.key == memberId
        else { return nil }
        return shown.value
    }

    private var selfPerson: BridgeLibraryMember? {
        store.people?.own
    }

    private func displayName(_ person: BridgeLibraryMember) -> String {
        person.profile?.name ?? String(localized: "No profile yet")
    }
}

// MARK: - The pages' sections

extension MacSettingsPeople {
    /// The invite sheet showing: the form, or an open invite's code.
    private enum InviteSheet: Identifiable {
        case form(InviteStorage)
        case code(inviteId: String)

        var id: String {
            switch self {
            case .form: ""
            case .code(let inviteId): inviteId
            }
        }
    }

    // MARK: - You

    private var youSection: some View {
        MacSection {
            if let profile = store.selfProfile {
                PictureRow(profile: profile, busy: task != nil, run: save)
                MacRow("Name", value: profile.name) {
                    MacButton("Change…") { renaming = true }
                }
            }
            if let me = selfPerson {
                MacRow("Role", value: me.membership.role.label)
            }
            if let profile = store.selfProfile {
                MacRow("Listening history") {
                    MacPopUpButton(
                        "Listening history",
                        selection: profile.historySharing,
                        select: { sharing in
                            save {
                                try await sync.setHistorySharing(sharing)
                            }
                        }
                    ) {
                        BridgeHistorySharing.popUpOptions
                    }
                    .disabled(task != nil)
                }
            }
            if let me = selfPerson {
                PageLinkRow(
                    title: "Devices",
                    value: me.membership.deviceCountText,
                    action: { subpage = .devices }
                )
            }
        } header: {
            Text("You")
        } footer: {
            if store.selfProfile != nil {
                Text(
                    "Who sees what you play, or Off to keep no record. Applies to new plays; earlier plays keep who could see them."
                )
            }
        }
    }

    // MARK: - People

    private var peopleSection: some View {
        MacSection {
            ForEach(others, id: \.membership.id) { person in
                let member = person.membership
                // Only an admin has anything to do on a person's page.
                PageLinkRow(
                    title: displayName(person),
                    avatar: person.profile.map { Avatar(profile: $0, size: 28) }
                        ?? Avatar(initials: "", size: 28),
                    value: member.roleAndDevicesText,
                    opens: store.selfIsAdmin,
                    action: { subpage = .person(memberId: member.id) }
                )
            }
            ForEach(store.inviteEntries, id: \.rowId) { entry in
                switch entry {
                case .open(let invite):
                    InviteRow(
                        invite: invite,
                        onOpen: { open(invite) }
                    )
                case .refused(let refused):
                    RefusedInviteRow(
                        refused: refused,
                        onDismiss: {
                            run(
                                failing: String(localized: "Removal failed")
                            ) {
                                try await sync.dismissRefusedInvite(
                                    refused.operation
                                )
                            }
                        }
                    )
                }
            }
        } header: {
            Text("People")
        } footer: {
            // The add action sits under the box, on the right, as System
            // Settings puts "Add Account…".
            if store.selfIsAdmin {
                MacSheetFooter {
                    MacButton("Invite…") { invite() }
                }
            }
        }
    }

    private var others: [BridgeLibraryMember] {
        store.people?.others ?? []
    }

    // MARK: - A person

    @ViewBuilder
    private func personSections(_ person: BridgeLibraryMember) -> some View {
        let member = person.membership
        AdminChangesSection(place: .member(member: String(member.id)))
        MacSection {
            MacRow("Role", value: member.role.label) {
                if let change = member.roleChange {
                    MacButton(verbatim: change.role.changeLabel) {
                        setRole(member, change.role)
                    }
                    .disabled(!change.enabled)
                }
            }
            .disabled(task != nil)
            if member.canRemove {
                MacRow("Remove from library…") {}
                    .pressing(
                        .removes {
                            removal = .person(member, name: displayName(person))
                        }
                    )
                    .disabled(task != nil)
            }
        } footer: {
            // Every member of a library reaches it the same way, so every
            // person has this line, or none does.
            if let keyLine = member.access?.keyLine {
                Text(verbatim: keyLine)
                    .textSelection(.enabled)
            }
            if store.selfIsAdmin, let computer = member.keepingComputer {
                Text(
                    verbatim: KeptLibraryWords.cannotRemove(
                        displayName(person),
                        computer: computer
                    )
                )
            }
        }
        devicesSections(person)
    }

    // MARK: - Devices

    /// A person's devices, each with a ⋯ menu that removes it when allowed; on
    /// this person's own page the device this Mac is reads "This device" with
    /// no menu, and Add device… sits under the box.
    @ViewBuilder
    private func devicesSections(_ person: BridgeLibraryMember) -> some View {
        let member = person.membership
        MacSection {
            ForEach(member.activeDevices, id: \.id) { device in
                MacRow {
                    if device.canRemove {
                        MacMoreMenu {
                            MacMenuItem("Remove…") {
                                removal = .device(device)
                            }
                        }
                        .disabled(task != nil)
                    }
                } label: {
                    // The second line says which row is this Mac, and which
                    // computer keeps the library.
                    VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                        Text(verbatim: device.name)
                        if let note = device.note {
                            Text(verbatim: note)
                                .themeText(.detail)
                                .foregroundStyle(Theme.textSecondary)
                        }
                    }
                }
            }
        } header: {
            // This person's own devices are the page; another's are a
            // section of theirs.
            if !member.isSelf {
                Text("Devices")
            }
        } footer: {
            if member.isSelf {
                MacSheetFooter {
                    MacButton("Add device…") { showAddDevice = true }
                }
            }
        }
        if member.formerDeviceCount > 0 {
            FormerDevicesDisclosure(
                devices: member.formerDevices,
                count: member.formerDeviceCount
            )
        }
    }

    /// The place whose admin changes `page` shows; the devices page shows
    /// none.
    private static func adminChangePlace(_ page: Subpage)
        -> BridgeAdminChangePlace?
    {
        switch page {
        case .people: .members
        case .person(let memberId): .member(member: memberId)
        case .devices: nil
        }
    }

    // MARK: - Actions

    /// SwiftUI may call this as the invite form makes way for the new
    /// invite's code, which leaves the code open.
    private func inviteSheetDismissed() {
        if case .code = inviteSheet { return }
        inviteCode.close()
    }

    /// The first invite whose request waits for a decision, other than
    /// those whose sheet the person closed, as the query last returned it.
    /// When the person closes a sheet, the page passes its invite to the
    /// query, and the sheet stays until the query returns without it.
    private var requestShown: BridgeInvite? {
        store.waitingRequest.shown?.value
    }

    /// Opens the form of a new invite. Only a library that syncs shows this
    /// page, so one with no recorded storage is a bug, which the page says.
    private func invite() {
        actionError = nil
        guard let location = configStore.storage else {
            let failure = logger.reportBug(
                operation: "Open an invite",
                detail:
                    "People and devices found no recorded storage to invite to",
                to: bugReports
            )
            actionError = DisplayError(failure)
            return
        }
        inviteSheet = .form(InviteStorage(location))
    }

    /// Open an invite from its row: its request to decide, or its code.
    private func open(_ invite: BridgeInvite) {
        if invite.requestToDecide != nil {
            closedRequests.remove(invite.id)
        }
        else {
            inviteSheet = .code(inviteId: invite.id)
        }
    }

    private func approve(_ invite: BridgeInvite) {
        guard let request = invite.requestToDecide else { return }
        run(failing: String(localized: "Approval failed")) {
            try await sync.approveJoinRequest(request)
        }
    }

    private func decline(_ invite: BridgeInvite) {
        guard let request = invite.requestToDecide else { return }
        run(failing: String(localized: "Decline failed")) {
            try await sync.declineJoinRequest(request)
        }
    }

    private func setRole(_ member: BridgeMember, _ role: BridgeMemberRole) {
        run(failing: String(localized: "Role change failed")) {
            try await sync.setMemberRole(member.id, role)
        }
    }

    private func remove(_ removal: Removal) {
        switch removal {
        case .person(let member, _):
            run(failing: String(localized: "Removal failed")) {
                try await sync.removeMember(member.id)
            }
            // The person is gone: their page with them.
            subpage = .people
        case .device(let device):
            run(failing: String(localized: "Removal failed")) {
                if let step = try await sync.removeDeviceLeavingStep(device.id)
                {
                    ask(step)
                }
            }
        }
    }

    /// Asks the person about `step` in the app's alert, which shows whichever
    /// page they are on by then.
    private func ask(_ step: DeviceCutOffStep) {
        uiStore.askAboutCutOff(step) { confirmCutOff($0) }
    }

    /// Tell the library the person cut a removed device off at the provider.
    private func confirmCutOff(_ device: UInt64) {
        run(failing: String(localized: "Confirmation failed")) {
            if let step = try await sync.confirmDeviceCutOffLeavingStep(device)
            {
                ask(step)
            }
        }
    }

    /// `run` for a change of what this person saved about themselves.
    private func save(_ operation: @escaping () async throws -> Void) {
        run(failing: String(localized: "Save failed"), operation)
    }

    /// Run a change of the page. It goes on after the person leaves the page,
    /// and the app's alert then shows its failure under `title`.
    private func run(
        failing title: String,
        _ operation: @escaping () async throws -> Void
    ) {
        actionError = nil
        let (presence, uiStore) = (presence, uiStore)
        task = UnansweredCommand.task(counting: commandCount) {
            defer { task = nil }
            do { try await operation() }
            catch is CancellationError {
                logger.debug("membership change cancelled")
            }
            catch {
                guard
                    let failure = logger.failure(
                        "membership change failed",
                        error
                    )
                else { return }
                presence.show(failure, orAlertIn: uiStore, title: title) {
                    actionError = $0
                }
            }
        }
    }
}

/// Why one of the store's reads failed once the people have been read, with
/// Retry, which reads them again. The section reads the failure itself, so
/// opening or closing an invite's code, which changes the reads the store looks
/// through for one, does not run the page's body.
private struct MembershipFailureSection: View {
    @CountsBody(MembershipFailureSection.self)
    private var countsBody

    @Environment(MembershipStore.self)
    private var store

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if let error = store.error {
            MacSection {
                MacNotice(
                    error: error,
                    action: error.retryAction(perform: store.retry)
                )
            }
        }
    }
}

/// A row that names a page, or a person: a title, what it holds, and a
/// chevron when it opens something.
private struct PageLinkRow: View {
    @CountsBody(PageLinkRow.self)
    private var countsBody

    let title: LocalizedStringKey?
    let verbatimTitle: String?
    /// The person's picture or initials before the title, when the row names
    /// a person.
    var avatar: Avatar?
    var tag: String?
    let value: String
    /// What the row's second line says while nothing is wrong.
    var note: String?
    /// Why the row's invite waits, in the danger tone under its name, in place
    /// of the note.
    var problem: String?
    var opens = true
    let action: () -> Void

    init(
        title: LocalizedStringKey,
        value: String,
        action: @escaping () -> Void
    ) {
        self.title = title
        verbatimTitle = nil
        self.value = value
        self.action = action
    }

    init(
        title: String,
        avatar: Avatar?,
        tag: String? = nil,
        value: String,
        note: String? = nil,
        problem: String? = nil,
        opens: Bool,
        action: @escaping () -> Void
    ) {
        self.title = nil
        verbatimTitle = title
        self.avatar = avatar
        self.tag = tag
        self.value = value
        self.note = note
        self.problem = problem
        self.opens = opens
        self.action = action
    }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow {
        } label: {
            if let title {
                Text(title)
            }
            else if let verbatimTitle {
                Text(verbatim: verbatimTitle)
            }
        }
        .lead {
            if let avatar {
                avatar
            }
        }
        .value(value)
        .note(
            (problem ?? note).map { Text(verbatim: $0) },
            tone: problem == nil ? nil : .danger
        )
        .chip(tag)
        .strong(verbatimTitle != nil)
        .pressing(opens ? .opens(action) : nil)
    }
}

/// An invite a sharing refusal ended, in its row's place: the address it was
/// to share with, why the provider refused and what to fix, and Dismiss,
/// which removes the notice for good.
private struct RefusedInviteRow: View {
    @CountsBody(RefusedInviteRow.self)
    private var countsBody

    let refused: BridgeRefusedInvite
    let onDismiss: () -> Void

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow {
            MacButton("Dismiss", kind: .borderless, action: onDismiss)
        } label: {
            Text(verbatim: refused.address)
        }
        .lead { Avatar(initials: refused.addressInitials, size: 28) }
        .note(
            Text(
                "Could not invite: \(localizedCoreString(refused.reasonKey))"
            ),
            tone: .danger
        )
        .strong()
    }
}

/// One of this device's open invites: the address it shares with (the key's
/// id on S3), marked invited, which a tap opens; "Shares access once online"
/// while its grant waits for this Mac to reach its storage; and why coven holds
/// its work, when it does. An invite to a library that a computer keeps names
/// nobody and has no picture: its row says which role it gives, when the person
/// made it and when it ends. Once approval has begun the row is the person's
/// name, marked joining, with the address beside it, and opens nothing:
/// nothing is left to decide or cancel.
private struct InviteRow: View {
    @CountsBody(InviteRow.self)
    private var countsBody

    let invite: BridgeInvite
    let onOpen: () -> Void

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if case .code(_, .joining(let name, let initials)) = invite.shown {
            PageLinkRow(
                title: name,
                avatar: Avatar(initials: initials, size: 28),
                tag: String(localized: "Joining"),
                value: invite.label ?? "",
                opens: false,
                action: {}
            )
        }
        else if let label = invite.label {
            PageLinkRow(
                title: label,
                avatar: invite.labelInitials.map {
                    Avatar(initials: $0, size: 28)
                },
                tag: String(localized: "Invited"),
                value: storageWait,
                problem: invite.held.map {
                    localizedCoreString($0.reason.key)
                },
                opens: true,
                action: onOpen
            )
        }
        else {
            PageLinkRow(
                title: invite.roleLine,
                avatar: nil,
                value: storageWait,
                note: invite.lifetimeLine,
                problem: invite.held.map {
                    localizedCoreString($0.reason.key)
                },
                opens: true,
                action: onOpen
            )
        }
    }

    private var storageWait: String {
        guard case .waitingForStorage = invite.shown else { return "" }
        return String(localized: "Shares access once online")
    }
}

/// A join request, titled with the name of who asks, and the number their
/// device shows, which Approve is for when it matches. Closing it keeps the request; the
/// invite's row opens it again.
struct MacSettingsInviteRequest: View {
    @CountsBody(MacSettingsInviteRequest.self)
    private var countsBody

    let name: String
    let confirmation: String
    let busy: Bool
    let error: DisplayError?
    let onApprove: () -> Void
    let onDecline: () -> Void
    let onClose: () -> Void

    var body: some View {
        MacSheet(
            "\(name) wants to join",
            message: "Approve them if their screen shows this code:",
            width: 400
        ) {
            VStack(alignment: .leading, spacing: ThemeSpace.group) {
                MacMatchCode(code: confirmation, dialog: true)
                if let error {
                    MacNotice(error: error, look: .quiet)
                }
            }
        } footer: {
            MacSheetFooter(
                lead: {
                    MacButton("Close", action: onClose)
                        .keyboardShortcut(.cancelAction)
                },
                trailing: {
                    MacButton("Decline", action: onDecline)
                        .disabled(busy)
                    MacButton("Approve", kind: .primary, action: onApprove)
                        .disabled(busy)
                }
            )
        }
        .countsLayout(countsBody)
    }
}
