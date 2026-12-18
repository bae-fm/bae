#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore

    /// A fake library's settings, membership and invitations.
    public final class FakeSettings: FakeConfigSettings, @unchecked Sendable {
        #if os(macOS)
            private let subsonic = Recorded<SilentSubsonic?>(nil)
            public let subsonicState = Recorded<BridgeSubsonicView?>(nil)
        #endif

        private let ratingChanged: @Sendable (BridgeRatingTarget) -> Void
        private let restoreCode: BridgeRestoreCodeShare?
        private let invites: FakeInvites
        private let subscribedNames = CallLog<String>()
        private let waitingReads =
            CallLog<(closed: [String], read: FakeOpenInvite)>()
        private let inviteReadList =
            CallLog<(inviteId: String, read: FakeOpenInvite)>()

        /// The library's name, which a read of it owes as its first value.
        public var libraryName: String?
        /// What this device keeps, which a read of it owes as its first value.
        public var deviceStorage: BridgeDeviceStorage?
        /// Who is in the library, which a read of them owes as its first value.
        public var membership: BridgeMembership?
        let membershipReads = CallLog<SilentMembers>()
        private let ratingState = Recorded<BridgeRatingSystems?>(nil)
        let nameReads = CallLog<SilentLibraryName>()
        let storageReads = CallLog<FakeDeviceStorage>()
        let ratingReads = CallLog<FakeRatingSystems>()

        private let people: BridgeMembersView?

        /// Settings of the library `libraryId` whose people read answers
        /// `people`, when the test gives it.
        public init(
            line: OwedAnswers,
            people: BridgeMembersView?,
            libraryId: String,
            restoreCode: BridgeRestoreCodeShare?,
            seed: FakeSettingsSeed?,
            ratingChanged: @escaping @Sendable (BridgeRatingTarget) -> Void
        ) {
            self.people = people
            membership = people.map { view in
                let members = (view.own.map { [$0] } ?? []) + view.others
                return BridgeMembership(
                    members: members.map(\.membership),
                    selfIsAdmin: view.own?.membership.role == .admin
                )
            }
            self.restoreCode = restoreCode
            self.ratingChanged = ratingChanged
            invites = FakeInvites(line: line)
            super.init(line: line, libraryId: libraryId, seed: seed)
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "FakeSettings requires an answer line and a rating callback."
            )
        }

        public override func getRecordedStorage() async throws
            -> BridgeRecordedStorage
        {
            try await line.call("getRecordedStorage") {
                LibrarySessionSeed.fake.recordedStorage
            }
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

        #if os(macOS)
            public override func setSubsonicEnabled(enabled: Bool)
                async throws
            {
                try await line.call("setSubsonicEnabled", "\(enabled)") {
                    updateConfig { $0.subsonic.enabled = enabled }
                }
            }

            public override func setSubsonicPort(port: UInt32)
                async throws
            {
                try await line.call("setSubsonicPort", "\(port)") {
                    updateConfig { $0.subsonic.port = port }
                }
            }

            public override func setSubsonicUsername(username: String)
                async throws
            {
                try await line.call("setSubsonicUsername", "\(username)") {
                    updateConfig { $0.subsonic.username = username }
                }
            }

            public override func setSubsonicNetwork(
                network: BridgeSubsonicNetwork
            )
                async throws
            {
                try await line.call("setSubsonicNetwork", "\(network)") {
                    updateConfig { $0.subsonic.network = network }
                }
            }

            public override func setSubsonicPassword(password: String)
                async throws
            {
                try await line.call("setSubsonicPassword", password) {
                    guard var view = subsonicState.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "setSubsonicPassword has no Subsonic fixture"
                        )
                    }
                    view.passwordSaved = true
                    oweSubsonic(view)
                }
            }

            public override func subscribeSubsonic() -> SubsonicSubscription {
                let read = SilentSubsonic(line: line)
                subsonic.change { $0 = read }
                if let view = subsonicState.value { read.values.owe(view) }
                return read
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

        public override func setRatingSystem(
            items: BridgeRatedItems,
            system: BridgeRatingSystem
        ) async throws {
            try await line.call("setRatingSystem", "\(items), \(system)") {
                self.changeRatingSystem(for: items, to: system)
            }
        }

        public override func libraryName() async throws -> String {
            try await line.call("libraryName") {
                guard let libraryName else {
                    preconditionFailure(
                        "the fake core has no library name for this library"
                    )
                }
                return libraryName
            }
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
            line.nextRead(of: "\(place)")
            record("adminChanges \(place)")
            return SilentAdminChanges(line: line)
        }

        public override func subscribeInvite(invite: String) throws
            -> OpenInviteSubscription
        {
            line.nextRead(of: "\(invite)")
            let read = FakeOpenInvite(line: line)
            inviteReadList.record((invite, read))
            return read
        }

        public override func subscribeWaitingJoinRequest(closed: [String])
            throws
            -> OpenInviteSubscription
        {
            line.nextRead(of: "\(closed)")
            let read = FakeOpenInvite(line: line)
            waitingReads.record((closed.sorted(), read))
            return read
        }

    }

    extension FakeSettings {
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

        public func deliverInvites(
            _ value: [BridgeInvite],
            refused: [BridgeRefusedInvite] = []
        ) {
            invites.values.deliver(
                value.map { .open(invite: $0) }
                    + refused.map { .refused(refused: $0) }
            )
        }

        #if os(macOS)
            /// The answer the test gives the running Subsonic status read.
            public func oweSubsonic(_ view: BridgeSubsonicView) {
                subsonicState.change { $0 = view }
                subsonic.value?.values.owe(view)
            }

        #endif

        /// The rating systems, which a read of them owes as its first value.
        public var ratingSystems: BridgeRatingSystems? {
            get { ratingState.value }
            set { ratingState.change { $0 = newValue } }
        }

        private func changeRatingSystem(
            for items: BridgeRatedItems,
            to system: BridgeRatingSystem
        ) {
            let changed = ratingState.change { current in
                guard var systems = current else {
                    preconditionFailure(
                        "The test must give the fake the library's rating systems"
                    )
                }
                switch items {
                case .albums: systems.albums = system
                case .tracks: systems.tracks = system
                }
                current = systems
                return systems
            }
            for read in ratingReads.all { read.values.owe(changed) }
        }
    }
#endif
