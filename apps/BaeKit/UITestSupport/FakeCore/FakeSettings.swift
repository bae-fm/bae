#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// The settings of `FakeAppHandle`: silent reads, and the membership and
    /// invite reads it records.
    public final class FakeSettings: BridgeSettings, @unchecked Sendable {
        public let config: FakeConfig
        private let line: OwedAnswers
        private let ratingChanged: @Sendable (BridgeRatingTarget) -> Void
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

        /// The library's name, which a read of it owes as its first value.
        public var libraryName: String?
        /// What this device keeps, which a read of it owes as its first value.
        public var deviceStorage: BridgeDeviceStorage?
        /// The rating systems, which a read of them owes as its first value.
        public var ratingSystems: BridgeRatingSystems?
        /// Who is in the library, which a read of them owes as its first value.
        public var membership: BridgeMembership?
        private let membershipReads = CallLog<SilentMembers>()
        private let configState = Recorded<BridgeConfig?>(nil)
        private let nameReads = CallLog<SilentLibraryName>()
        private let storageReads = CallLog<FakeDeviceStorage>()
        private let ratingReads = CallLog<FakeRatingSystems>()

        /// The preferences the writes change, which the config reads follow.
        /// A test that changes them from outside hands the new value on with
        /// `changeConfig`, after `startWith` gave the ones the service started
        /// with.
        public func changeConfig(_ change: (inout BridgeConfig) -> Void) {
            guard var config = configState.value else {
                preconditionFailure(
                    "a test changed the preferences before it gave the ones the service starts with (startWith)"
                )
            }
            change(&config)
            configState.change { $0 = config }
            self.config.values.deliver(config)
        }

        /// Gives the preferences the service starts with.
        public func startWith(_ config: BridgeConfig) {
            configState.change { $0 = config }
        }

        /// The library's name changed to `name`.
        public func deliverMembership(_ value: BridgeMembership) {
            membership = value
            for read in membershipReads.all { read.values.deliver(value) }
        }

        public func deliverLibraryName(_ name: String) {
            libraryName = name
            for read in nameReads.all { read.values.deliver(name) }
        }

        public func setDeviceStorage(_ storage: BridgeDeviceStorage) {
            deviceStorage = storage
            for read in storageReads.all { read.values.deliver(storage) }
        }

        public func deliverRatingSystems(_ systems: BridgeRatingSystems) {
            ratingSystems = systems
            for read in ratingReads.all { read.values.deliver(systems) }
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
            restoreCode: BridgeRestoreCodeShare? = nil,
            ratingChanged: @escaping @Sendable (BridgeRatingTarget) -> Void
        ) {
            self.line = line
            self.people = people
            membership = people.map { view in
                let members = (view.own.map { [$0] } ?? []) + view.others
                return BridgeMembership(
                    members: members.map(\.membership),
                    selfIsAdmin: view.own?.membership.role == .admin
                )
            }
            self.libraryId = libraryId
            self.restoreCode = restoreCode
            self.ratingChanged = ratingChanged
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

        public override func setRating(
            target: BridgeRatingTarget,
            stars: BridgeStars?
        ) async throws {
            try await line.call(
                "setRating",
                "\(target), \(String(describing: stars))"
            ) {
                ratingChanged(target)
            }
        }

        public override func setHearted(
            target: BridgeRatingTarget,
            hearted: Bool
        ) async throws {
            try await line.call("setHearted", "\(target), \(hearted)") {
                ratingChanged(target)
            }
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
            let read = SilentLibraryName(line: line)
            if let libraryName { read.values.owe(libraryName) }
            nameReads.record(read)
            return read
        }

        public override func subscribeDeviceStorage()
            -> DeviceStorageSubscription
        {
            let read = FakeDeviceStorage(line: line, storage: deviceStorage)
            storageReads.record(read)
            return read
        }

        public override func subscribeRatingSystems()
            -> RatingSystemsSubscription
        {
            let read = FakeRatingSystems(
                line: line,
                systems: ratingSystems
                    ?? BridgeRatingSystems(
                        albums: .stars,
                        tracks: .stars,
                        canChange: false
                    )
            )
            ratingReads.record(read)
            return read
        }

        // MARK: Writes

        public override func setPauseBetweenSides(enabled: Bool) async throws {
            try await line.call("setPauseBetweenSides", "\(enabled)") {}
            changeConfig {
                $0.pauseBetweenSides = enabled
            }
        }

        public override func setSidePauseCountdown(
            countdown: BridgeSidePauseCountdown
        )
            async throws
        {
            try await line.call("setSidePauseCountdown", "\(countdown)") {}
            changeConfig { $0.sidePauseCountdown = countdown }
        }

        public override func setLoudness(loudness: BridgeLoudness) async throws
        {
            try await line.call("setLoudness", "\(loudness)") {}
            changeConfig { $0.loudness = loudness }
        }

        public override func setMaxConcurrentDownloads(n: UInt32) async throws {
            try await line.call("setMaxConcurrentDownloads", "\(n)") {}
            changeConfig { $0.maxConcurrentDownloads = n }
        }

        public override func setAskBeforeUnpinning(enabled: Bool) async throws {
            try await line.call("setAskBeforeUnpinning", "\(enabled)") {}
            changeConfig { $0.askBeforeUnpinning = enabled }
        }

        public override func setRatingSystem(
            items: BridgeRatedItems,
            system: BridgeRatingSystem
        ) async throws {
            try await line.call("setRatingSystem", "\(items), \(system)") {}
        }

        public override func renameLibrary(name: String) async throws {
            try await line.call("renameLibrary", name) {}
            deliverLibraryName(name)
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

        public override func clearCache() async throws {
            try await line.call("clearCache") {}
        }

        public override func setCacheLimit(choice: BridgeCacheLimitChoice)
            async throws
        {
            try await line.call("setCacheLimit", "\(choice)") {}
        }

        public override func subscribeMembers() -> MembersSubscription {
            record("members")
            let read = SilentMembers(line: line)
            if let membership { read.values.owe(membership) }
            membershipReads.record(read)
            return read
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
#endif
