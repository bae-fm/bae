#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// A fake library's people, their invites and devices. A write applies to
    /// the people or the reads, as core's does.
    public class FakeMemberSettings: FakeConfigSettings, @unchecked Sendable {
        private let invites: FakeInvites
        private let subscribedNames = CallLog<String>()
        private let waitingReads =
            CallLog<(closed: [String], read: FakeOpenInvite)>()
        private let inviteReadList =
            CallLog<(inviteId: String, read: FakeOpenInvite)>()

        /// What an invite's creation fails with, when a test sets it.
        public let inviteError = Recorded<BridgeError?>(nil)
        /// What a cancel of an invite fails with, when a test sets it.
        public let cancelInviteError = Recorded<BridgeError?>(nil)
        /// What starting a read of an invite fails with, when a test sets it.
        public let inviteReadError = Recorded<BridgeError?>(nil)
        /// What a rename of the profile fails with, when a test sets it.
        public let renameProfileError = Recorded<BridgeError?>(nil)
        /// What a write of the picture fails with, when a test sets it.
        public let avatarError = Recorded<BridgeError?>(nil)
        /// What a change of a person's role fails with, when a test sets it.
        public let memberRoleError = Recorded<BridgeError?>(nil)

        /// What a read of the people made from now on fails with, when a
        /// test sets it.
        public let peopleReadError = Recorded<BridgeError?>(nil)
        /// What removing a device fails with, when a test sets it.
        public let removeDeviceError = Recorded<BridgeError?>(nil)

        /// The invite whose join request waits, which a read of the waiting
        /// request owes as its first value unless it leaves the invite out,
        /// when a test sets it.
        public let waitingInvite = Recorded<BridgeInvite?>(nil)

        /// The invite a read of it owes as its first value.
        public var openInvite: BridgeInvite?
        /// What a dismissal of an admin change fails with, when a test sets it.
        public let acknowledgeAdminChangeError = Recorded<BridgeError?>(nil)
        /// Who is in the library, which a read of them owes as its first value.
        public var membership: BridgeMembership?
        let membershipReads = CallLog<SilentMembers>()

        private let peopleState: Recorded<BridgeMembersView?>
        private let peopleReads = CallLog<SilentPeople>()
        private let memberReadList =
            CallLog<(id: String, read: FakeMember)>()
        private let adminChangeReadList =
            CallLog<(place: String, read: SilentAdminChanges)>()
        private let pairings: FakeAddDevicePairings
        private let removalState = Recorded(
            BridgeDeviceRemoval(instruction: nil, offersCutOff: false)
        )
        private let cutOffState = Recorded(BridgeDeviceCutOff.confirmed)

        public override func subscribeMembers() -> MembersSubscription {
            record("members")
            let read = SilentMembers(line: line)
            if let membership { read.values.owe(membership) }
            membershipReads.record(read)
            return read
        }

        public override func subscribeMembersView() -> MembersViewSubscription {
            record("membersView")
            let read = SilentPeople(
                line: line,
                people: peopleState.value,
                failure: peopleReadError.value
            )
            peopleReads.record(read)
            return read
        }

        public override func subscribeInvites() -> InvitesSubscription {
            record("invites")
            return invites.subscribe()
        }

        public override func subscribeAdminChanges(
            place: BridgeAdminChangePlace
        )
            throws -> AdminChangesSubscription
        {
            record("adminChanges \(place)")
            let read = SilentAdminChanges(
                line: line,
                arguments: .of("\(place)")
            )
            adminChangeReadList.record(("\(place)", read))
            return read
        }

        public override func subscribeInvite(invite: String) throws
            -> OpenInviteSubscription
        {
            try inviteRead(invite)
        }

        public override func subscribeWaitingJoinRequest(closed: [String])
            throws
            -> OpenInviteSubscription
        {
            let read = FakeOpenInvite(line: line, arguments: .of("\(closed)"))
            oweWaitingInvite(to: read, leavingOut: closed)
            waitingReads.record((closed.sorted(), read))
            return read
        }

        public override func subscribeMember(member: String) throws
            -> MemberSubscription
        {
            let read = FakeMember(
                line: line,
                member: self.member(member, in: peopleState.value),
                id: member
            )
            memberReadList.record((member, read))
            return read
        }

        public override func setMemberRole(
            member: String,
            role: BridgeMemberRole
        ) async throws {
            let asked = "\(member), \(role)"
            try await write("setMemberRole", asked, failing: memberRoleError) {
                setRole(role, of: member)
            }
        }

        public override func removeMember(member: String) async throws {
            try await line.cancellableWrite("removeMember", member) {
                dropMember(member)
            }
        }

        public override func removeDevice(device: UInt64) async throws
            -> BridgeDeviceRemoval
        {
            try await line.cancellableWrite("removeDevice", "\(device)") {
                if let error = removeDeviceError.value { throw error }
                dropDevice(device)
                return removalState.value
            }
        }

        public override func confirmDeviceCutOff(device: UInt64) async throws
            -> BridgeDeviceCutOff
        {
            try await line.cancellableWrite("confirmDeviceCutOff", "\(device)")
            {
                cutOffState.value
            }
        }

        /// The fake's people have no picture bytes, so a person with a picture
        /// shows their initials.
        public override func avatar(member: String) async throws -> Data? {
            try await line.cancellableRead(
                OwedAnswers.ImageFetch.avatar.rawValue,
                member
            ) { nil }
        }

        public override func renameProfile(name: String) async throws {
            try await write("renameProfile", name, failing: renameProfileError)
            {
                changePeople { view in view.own?.profile?.name = name }
            }
        }

        public override func setAvatar(bytes: Data?) async throws {
            let picture = bytes == nil ? "none" : "picture"
            let removes = bytes == nil
            try await write("setAvatar", picture, failing: avatarError) {
                changePeople { view in
                    view.own?.profile?.avatarVersion =
                        removes ? nil : "picture-1"
                }
            }
        }

        public override func setHistorySharing(sharing: BridgeHistorySharing)
            async throws
        {
            try await line.cancellableWrite("setHistorySharing", "\(sharing)") {
                changePeople { view in
                    view.own?.profile?.historySharing = sharing
                }
            }
        }

        public override func inviteMember(
            role: BridgeMemberRole,
            access: BridgeInviteAccess,
            lifetime: BridgeInviteLifetime
        ) async throws -> String {
            let asked = "\(role), \(named(access)), \(lifetime)"
            try await write("inviteMember", asked, failing: inviteError) {}
            return "invite-1"
        }

        public override func cancelInvite(invite: String) async throws {
            try await write("cancelInvite", invite, failing: cancelInviteError)
            {
                endInvite(invite)
            }
        }

        public override func dismissRefusedInvite(operation: Int64)
            async throws
        {
            try await write("dismissRefusedInvite", "\(operation)") {
                invites.removeRefused(operation)
            }
        }

        public override func approveJoinRequest(request: BridgeJoinRequest)
            async throws
        {
            try await answerJoinRequest("approveJoinRequest", request)
        }

        public override func declineJoinRequest(request: BridgeJoinRequest)
            async throws
        {
            try await answerJoinRequest("declineJoinRequest", request)
        }

        public override func acknowledgeAdminChange(operation: Int64)
            async throws
        {
            try await write(
                "acknowledgeAdminChange",
                "\(operation)",
                failing: acknowledgeAdminChangeError
            ) {
                oweAdminChanges(BridgeAdminChanges(changes: [], any: false))
            }
        }

        public override func holdInviteScreenSync() -> BridgeInviteScreenHold {
            line.record("holdInviteScreenSync")
            return FakeInviteScreenHold(line: line)
        }

        public override func addDevice() async throws -> BridgeAddDevice {
            try await line.cancellableWrite("addDevice") { [pairings] in
                pairings.start()
            }
        }

        public override func followAddDevice(pairing: String) throws
            -> AddDeviceStatusSubscription
        {
            pairings.follow(pairing)
        }

        public override func approveAddDevice(request: BridgeAddDeviceRequest)
            async throws
        {
            try await pairings.answer(
                "approveAddDevice",
                to: request,
                moving: .approved(deviceName: request.info().deviceName)
            )
        }

        public override func declineAddDevice(request: BridgeAddDeviceRequest)
            async throws
        {
            try await pairings.answer(
                "declineAddDevice",
                to: request,
                moving: .ended(end: .declined)
            )
        }

        public override func endAddDevice(pairing: String) async throws {
            try await line.cancellableWrite("endAddDevice", pairing) {}
        }

        public init(
            line: OwedAnswers,
            people: BridgeMembersView?,
            libraryId: String,
            seed: FakeSettingsSeed?
        ) {
            peopleState = Recorded(people)
            membership = people.map(Self.membership(of:))
            invites = FakeInvites(line: line)
            pairings = FakeAddDevicePairings(line: line)
            super.init(line: line, libraryId: libraryId, seed: seed)
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }
    }

    extension FakeMemberSettings {
        /// The membership and library-name reads opened so far, in order.
        public var subscribed: [String] { subscribedNames.all }
        /// How many times an invites read has been ended.
        public var invitesCancels: Int { invites.cancels }

        /// The reads of the waiting join request opened so far, each with the
        /// invites it leaves out, in order.
        public var waitingRequestReads:
            [(closed: [String], read: FakeOpenInvite)]
        {
            waitingReads.all
        }

        /// The reads of one person opened so far, each with its member id, in
        /// order.
        public var memberReads: [(id: String, read: FakeMember)] {
            memberReadList.all
        }

        /// The reads of one invite opened so far, each with its invite id, in
        /// order.
        public var inviteReads: [(inviteId: String, read: FakeOpenInvite)] {
            inviteReadList.all
        }

        /// What removing a device answers.
        public var deviceRemoval: BridgeDeviceRemoval {
            get { removalState.value }
            set { removalState.change { $0 = newValue } }
        }

        /// What confirming a device's cut-off answers.
        public var deviceCutOff: BridgeDeviceCutOff {
            get { cutOffState.value }
            set { cutOffState.change { $0 = newValue } }
        }

        /// The people changed to `view`, which the fake owes to every read of
        /// them and of one of them. A call that changes the people is still on
        /// its way to the app here, so a value handed on at once would race
        /// the call's answer.
        public func owePeople(_ view: BridgeMembersView) {
            peopleReadError.change { $0 = nil }
            peopleState.change { $0 = view }
            for read in peopleReads.all { read.values.owe(view) }
            for (id, read) in memberReadList.all {
                read.values.owe(member(id, in: view))
            }
        }

        /// Each read of the people, open or yet to be made, fails with
        /// `error` until the people are next owed to them.
        public func failPeople(_ error: BridgeError) {
            peopleReadError.change { $0 = error }
            for read in peopleReads.all { read.values.owe(failure: error) }
        }

        /// The admin changes of the place whose reads are open changed.
        public func deliverAdminChanges(_ changes: BridgeAdminChanges) {
            for (_, read) in adminChangeReadList.all {
                read.values.deliver(changes)
            }
        }

        /// The status of the pairing `pairing` moved to `status`.
        public func deliverAddDeviceStatus(
            _ status: BridgeAddDeviceStatus,
            to pairing: String
        ) {
            pairings.deliver(status, to: pairing)
        }

        /// A read of the status of the pairing `pairing` failed with `error`.
        public func failAddDeviceStatus(
            _ error: any Error,
            of pairing: String
        ) {
            pairings.fail(error, of: pairing)
        }

        private func oweWaitingInvite(
            to read: FakeOpenInvite,
            leavingOut closed: [String]
        ) {
            if let invite = waitingInvite.value {
                read.values.owe(closed.contains(invite.id) ? nil : invite)
            }
        }

        /// Who an invite is for, as its recorded creation names them. A key's
        /// secret stays out of the record.
        private func named(_ access: BridgeInviteAccess) -> String {
            switch access {
            case .providerAccount(let email): "account \(email)"
            case .s3AccessKey(let accessKeyId, _): "new key \(accessKeyId)"
            case .heldS3AccessKey: "held key"
            case .keepingComputer: "no access of the person's own"
            }
        }

        /// End the invite `invite`: it leaves the open invites, and each read
        /// of it answers with none.
        private func endInvite(_ invite: String) {
            invites.removeOpen(invite)
            for (inviteId, read) in inviteReadList.all where inviteId == invite
            {
                read.values.owe(nil)
            }
        }

        /// A new read of the invite with the id `invite`, or `inviteReadError`
        /// when a test sets it.
        private func inviteRead(_ invite: String) throws -> FakeOpenInvite {
            if let error = inviteReadError.value { throw error }
            let read = FakeOpenInvite(line: line, arguments: .of("\(invite)"))
            if let openInvite, openInvite.id == invite {
                read.values.owe(openInvite)
            }
            inviteReadList.record((invite, read))
            return read
        }

        /// The admin changes changed to `changes`, which the fake owes to each
        /// read of them.
        private func oweAdminChanges(_ changes: BridgeAdminChanges) {
            for (_, read) in adminChangeReadList.all {
                read.values.owe(changes)
            }
        }

        /// Applies a write to the people, as core does, and tells their reads.
        private func changePeople(_ change: (inout BridgeMembersView) -> Void) {
            guard var view = peopleState.value else {
                preconditionFailure("The test must give the fake the people")
            }
            change(&view)
            owePeople(view)
        }

        private func setRole(_ role: BridgeMemberRole, of member: String) {
            changePeople { view in
                for index in view.others.indices
                where view.others[index].membership.id == member {
                    view.others[index].membership.role = role
                    view.others[index].membership.roleChange =
                        BridgeMemberRoleChange(
                            role: role == .admin ? .member : .admin,
                            enabled: true
                        )
                }
            }
        }

        private func dropMember(_ member: String) {
            changePeople { view in
                view.others.removeAll { $0.membership.id == member }
            }
        }

        private func dropDevice(_ device: UInt64) {
            changePeople { view in
                view.own?.membership.activeDevices.removeAll { $0.id == device }
                for index in view.others.indices {
                    view.others[index].membership.activeDevices
                        .removeAll { $0.id == device }
                }
            }
        }

        private static func membership(of view: BridgeMembersView)
            -> BridgeMembership
        {
            let members = (view.own.map { [$0] } ?? []) + view.others
            return BridgeMembership(
                members: members.map(\.membership),
                selfIsAdmin: view.own?.membership.role == .admin
            )
        }

        private func member(_ id: String, in view: BridgeMembersView?)
            -> BridgeLibraryMember?
        {
            ((view?.own.map { [$0] } ?? []) + (view?.others ?? []))
                .first { $0.membership.id == id }
        }

        /// A write a test can hold, which a cancel of its caller ends and
        /// which fails with `error` when a test sets one.
        func write(
            _ name: String,
            _ argument: String,
            failing error: Recorded<BridgeError?>? = nil,
            change: @Sendable () -> Void
        ) async throws {
            try await line.cancellableWrite(name, argument) {
                if let error = error?.value { throw error }
                change()
            }
        }

        /// The approval or refusal of a join request, after which no request
        /// waits.
        private func answerJoinRequest(
            _ name: String,
            _ request: BridgeJoinRequest
        ) async throws {
            try await line.cancellableWrite(name, request.info().invite) {
                for (_, read) in waitingReads.all { read.values.owe(nil) }
            }
        }

        func record(_ name: String) {
            subscribedNames.record(name)
        }

        public func deliverInvites(
            _ value: [BridgeInvite],
            refused: [BridgeRefusedInvite] = []
        ) {
            invites.deliver(
                value.map { .open(invite: $0) }
                    + refused.map { .refused(refused: $0) }
            )
        }
    }
#endif
