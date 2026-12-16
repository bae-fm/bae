#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// The settings of `FakeAppHandle`: silent reads, and the membership and
    /// invite reads it records.
    public final class FakeSettings: BridgeSettings, @unchecked Sendable {
        public let config: FakeConfig
        private let deviceStorage = Recorded<BridgeDeviceStorage?>(nil)
        private let line: OwedAnswers
        private let restoreCode: BridgeRestoreCodeShare?
        private let invites: FakeInvites
        private let subscribedNames = CallLog<String>()
        private let waitingReads =
            CallLog<(closed: [String], read: FakeOpenInvite)>()
        private let inviteReadList =
            CallLog<(inviteId: String, read: FakeOpenInvite)>()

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

        /// The reads of one invite opened so far, each with its invite id, in
        /// order.
        public var inviteReads: [(inviteId: String, read: FakeOpenInvite)] {
            inviteReadList.all
        }

        private func record(_ name: String) {
            subscribedNames.record(name)
        }

        private let people: BridgeMembersView?
        private let libraryId: String

        /// Settings of the library `libraryId` whose people read answers
        /// `people`, when the test gives it.
        public init(
            line: OwedAnswers,
            people: BridgeMembersView? = nil,
            libraryId: String = "library-1",
            restoreCode: BridgeRestoreCodeShare? = nil
        ) {
            self.line = line
            self.people = people
            self.libraryId = libraryId
            self.restoreCode = restoreCode
            config = FakeConfig(line: line)
            invites = FakeInvites(line: line)
            super.init(noHandle: BridgeSettings.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        /// A freshly opened library's configuration, which the session's
        /// open reads once.
        public override func getConfig() async throws -> BridgeConfig {
            try await line.call("getConfig") { .fake(libraryId: libraryId) }
        }

        public override func getSaving() async throws -> BridgeSaving {
            try await line.call("getSaving") { LibrarySessionSeed.fake.saving }
        }

        public override func getRecordedStorage() async throws
            -> BridgeRecordedStorage
        {
            try await line.call("getRecordedStorage") {
                LibrarySessionSeed.fake.recordedStorage
            }
        }

        public override func subscribeConfig() -> ConfigSubscription {
            line.record("subscribeConfig")
            config.values.made()
            return config
        }

        public override func subscribeDeviceStorage()
            -> DeviceStorageSubscription
        {
            line.record("subscribeDeviceStorage")
            return FakeDeviceStorage(
                line: line,
                measurement: deviceStorage.value
            )
        }

        public func setDeviceStorage(_ measurement: BridgeDeviceStorage) {
            deviceStorage.change { $0 = measurement }
        }

        public override func subscribeRatingSystems()
            -> RatingSystemsSubscription
        {
            line.record("subscribeRatingSystems")
            return FakeRatingSystems(line: line)
        }

        public override func setMaxConcurrentDownloads(n: UInt32) async throws {
            try await line.call("setMaxConcurrentDownloads", String(n)) {}
        }

        public override func generateRestoreCode() async throws
            -> BridgeRestoreCodeShare
        {
            guard let restoreCode else {
                preconditionFailure(
                    "the fake core has no restore code for this library"
                )
            }
            return try await line.call("generateRestoreCode") { restoreCode }
        }

        public override func subscribeSaving() -> SavingSubscription {
            SilentSaving(line: line)
        }

        /// The app tells core the language it is shown in as it starts.
        public override func setSortLanguage(tag: String) async throws {
            try await line.call("setSortLanguage", tag) {}
        }

        #if os(macOS)
            public override func subscribeSubsonic() -> SubsonicSubscription {
                SilentSubsonic(line: line)
            }

            /// The app asks core to check a Discogs key it saved while offline, as
            /// it starts.
            public override func revalidateDiscogsToken() async throws {
                try await line.call("revalidateDiscogsToken") {}
            }
        #endif

        public override func subscribeRecordedStorage()
            -> RecordedStorageSubscription
        {
            SilentRecordedStorage(line: line)
        }

        public override func subscribeLibraryName() -> LibraryNameSubscription {
            record("libraryName")
            return SilentLibraryName(line: line)
        }

        public override func subscribeMembers() -> MembersSubscription {
            record("members")
            return SilentMembers(line: line)
        }

        public override func subscribeMembersView() -> MembersViewSubscription {
            record("membersView")
            return SilentPeople(line: line, people: people)
        }

        public override func subscribeInvites() -> InvitesSubscription {
            record("invites")
            invites.subscriptionMade()
            return invites
        }

        public override func subscribeAdminChanges(
            place: BridgeAdminChangePlace
        )
            throws -> AdminChangesSubscription
        {
            record("adminChanges \(place)")
            return SilentAdminChanges(line: line)
        }

        public override func subscribeInvite(invite: String) throws
            -> OpenInviteSubscription
        {
            let read = FakeOpenInvite(line: line)
            inviteReadList.record((invite, read))
            return read
        }

        public override func subscribeWaitingJoinRequest(closed: [String])
            throws
            -> OpenInviteSubscription
        {
            let read = FakeOpenInvite(line: line)
            waitingReads.record((closed.sorted(), read))
            return read
        }

        public func deliverInvites(
            _ value: [BridgeInvite],
            refused: [BridgeRefusedInvite] = []
        ) {
            invites.values.deliver(
                value.map { .open(invite: $0) }
                    + refused.map { .refused(refused: $0) }
            )
        }
    }

    /// The Storage page's measurement as the test supplies it.
    private final class FakeDeviceStorage: DeviceStorageSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeDeviceStorage>

        init(line: OwedAnswers, measurement: BridgeDeviceStorage?) {
            values = PullQueue(line: line, name: "DeviceStorageSubscription")
            if let measurement { values.owe(measurement) }
            super.init(noHandle: DeviceStorageSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake storage measurement needs an answer line"
            )
        }

        override func next() async throws -> BridgeDeviceStorage {
            try await values.next()
        }
        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    private final class FakeRatingSystems: RatingSystemsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeRatingSystems>

        init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "RatingSystemsSubscription")
            values.owe(
                BridgeRatingSystems(
                    albums: .stars,
                    tracks: .stars,
                    canChange: false
                )
            )
            super.init(noHandle: RatingSystemsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake rating systems read needs an answer line"
            )
        }

        override func next() async throws -> BridgeRatingSystems {
            try await values.next()
        }
        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
