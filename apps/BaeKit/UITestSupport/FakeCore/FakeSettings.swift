#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// The preferences, membership and invitations of a fake library.
    public final class FakeSettings: FakeStoredSettings, @unchecked Sendable {
        public let config: FakeConfig
        let configState = Recorded<BridgeConfig?>(nil)
        private let usesSettingsFixture: Bool
        public let detailWriteError = Recorded<BridgeError?>(nil)

        #if os(macOS)
            private let subsonic = Recorded<SilentSubsonic?>(nil)
            public let subsonicState = Recorded<BridgeSubsonicView?>(nil)
            public let mcpWriteError = Recorded<BridgeError?>(nil)
            public let discogsToken = Recorded<String?>(nil)
            public let discogsSaveOutcome = Recorded(
                BridgeDiscogsSaveOutcome.valid
            )
            public let discogsRecheckStatus = Recorded<
                BridgeDiscogsTokenStatus?
            >(nil)
        #endif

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
        let membershipReads = CallLog<SilentMembers>()
        let nameReads = CallLog<SilentLibraryName>()
        let storageReads = CallLog<FakeDeviceStorage>()
        let ratingReads = CallLog<FakeRatingSystems>()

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
            seed: FakeSettingsSeed? = nil,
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
            self.libraryId = libraryId
            self.restoreCode = restoreCode
            self.ratingChanged = ratingChanged
            config = FakeConfig(line: line)
            usesSettingsFixture = seed != nil
            invites = FakeInvites(line: line)
            super.init(line: line, saving: seed?.saving)
            if let seed {
                startWith(seed.config)
                config.values.owe(seed.config)
            }
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        /// A freshly opened library's configuration, which the session's
        /// open reads once.
        public override func getConfig() async throws -> BridgeConfig {
            try await line.call("getConfig") {
                configState.value ?? .fake(libraryId: libraryId)
            }
        }

        public override func getSaving() async throws -> BridgeSaving {
            try await line.call("getSaving") {
                savingState ?? LibrarySessionSeed.fake.saving
            }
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

        public override func setMetadataSourceEnabled(
            source: BridgeLookupCatalog,
            enabled: Bool
        ) async throws {
            try await line.call(
                "setMetadataSourceEnabled",
                "\(source), \(enabled)"
            ) {
                try updateConfig { config in
                    guard
                        let index = config.lookupCatalogs.firstIndex(where: {
                            $0.catalog == source
                        })
                    else {
                        preconditionFailure(
                            "the test gave no setting for \(source)"
                        )
                    }
                    guard enabled || config.lookupCatalogs[index].canChange
                    else {
                        throw BridgeError.Diagnostic(
                            category: .config,
                            detail:
                                "\(source) is the only source left to search"
                        )
                    }
                    config.lookupCatalogs[index].availability =
                        enabled
                        ? (source == .discogs && !config.discogsUsable
                            ? .notConfigured : .on)
                        : .off
                    if source == .discogs, !enabled {
                        #if os(macOS)
                            discogsToken.change { $0 = nil }
                        #endif
                        config.discogsTokenStatus = .notConfigured
                        config.discogsUsable = false
                    }
                    Self.updateCatalogChoices(&config)
                }
            }
        }

        /// The app tells core the language it is shown in as it starts.
        public override func setSortLanguage(tag: String) async throws {
            try await line.call("setSortLanguage", tag) {}
        }

        #if os(macOS)
            public override func getMcpServerStatus() async throws
                -> BridgeServerStatus
            {
                try await line.call("getMcpServerStatus") {
                    guard let mcp = configState.value?.mcp else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail: "getMcpServerStatus has no settings fixture"
                        )
                    }
                    guard mcp.enabled else { return .disabled }
                    return .running(url: "http://127.0.0.1:\(mcp.port)/mcp")
                }
            }

            public override func setMcpServerConfig(enabled: Bool, port: UInt16)
                async throws
            {
                try await line.call("setMcpServerConfig", "\(enabled), \(port)")
                {
                    if let error = mcpWriteError.value { throw error }
                    let config = BridgeMcpConfig(enabled: enabled, port: port)
                    updateConfig { $0.mcp = config }
                }
            }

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

            public override func getDiscogsToken() async throws -> String? {
                try await line.call("getDiscogsToken") { discogsToken.value }
            }

            public override func saveDiscogsToken(token: String) async throws
                -> BridgeDiscogsSaveOutcome
            {
                try await line.call("saveDiscogsToken", token) {
                    let outcome = discogsSaveOutcome.value
                    switch outcome {
                    case .rejected:
                        break
                    case .valid, .unvalidated:
                        discogsToken.change { $0 = token }
                        updateConfig {
                            Self.setDiscogsStatus(
                                outcome == .valid ? .valid : .unvalidated,
                                in: &$0
                            )
                        }
                    }
                    return outcome
                }
            }

            /// The app rechecks a Discogs key it saved while offline.
            public override func revalidateDiscogsToken() async throws {
                try await line.call("revalidateDiscogsToken") {
                    guard let status = discogsRecheckStatus.value else {
                        return
                    }
                    updateConfig { Self.setDiscogsStatus(status, in: &$0) }
                }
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

        public override func setAlbumHeadDetail(detail: BridgeAlbumHeadDetail)
            async throws
        {
            try await line.call("setAlbumHeadDetail", "\(detail)") {
                if let error = detailWriteError.value { throw error }
                updateConfig { $0.albumHeadDetail = detail }
            }
        }

        public override func setMaxConcurrentUploads(n: UInt32)
            async throws
        {
            try await line.call("setMaxConcurrentUploads", "\(n)") {
                updateConfig { $0.maxConcurrentUploads = n }
            }
        }

        public override func setIdentifyAutomatically(enabled: Bool)
            async throws
        {
            try await line.call("setIdentifyAutomatically", "\(enabled)") {
                updateConfig { $0.identifyAutomatically = enabled }
            }
        }

        public override func setImportWhenIdentified(enabled: Bool)
            async throws
        {
            try await line.call("setImportWhenIdentified", "\(enabled)") {
                updateConfig { $0.importWhenIdentified = enabled }
            }
        }

        public override func setImportDestination(
            destination: BridgeImportDestination
        )
            async throws
        {
            try await line.call("setImportDestination", "\(destination)") {
                updateConfig { $0.importDestination = destination }
            }
        }

        public override func setSaveEmbedCover(on: Bool)
            async throws
        {
            try await line.call("setSaveEmbedCover", "\(on)") {
                updateConfig { $0.saveExtras.embedCover = on }
            }
        }

        public override func setSaveCoverFile(on: Bool)
            async throws
        {
            try await line.call("setSaveCoverFile", "\(on)") {
                updateConfig { $0.saveExtras.coverFile = on }
            }
        }

        public override func setSaveLoudnessTags(on: Bool)
            async throws
        {
            try await line.call("setSaveLoudnessTags", "\(on)") {
                updateConfig { $0.saveExtras.loudnessTags = on }
            }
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

    extension FakeSettings {
        func updateConfig(_ change: (inout BridgeConfig) throws -> Void)
            rethrows
        {
            try configState.change { current in
                guard var value = current else {
                    preconditionFailure(
                        "the test gave no preferences to update"
                    )
                }
                try change(&value)
                guard value != current else { return }
                current = value
                if usesSettingsFixture {
                    config.values.owe(value)
                }
                else {
                    config.values.deliver(value)
                }
            }
        }

        private static func updateCatalogChoices(_ config: inout BridgeConfig) {
            let asked = config.lookupCatalogs.filter { $0.availability == .on }
            let last = asked.count == 1 ? asked.first?.catalog : nil
            config.hasSourceToSearch = !asked.isEmpty
            for index in config.lookupCatalogs.indices {
                config.lookupCatalogs[index].canChange =
                    config.lookupCatalogs[index].catalog != last
            }
        }

        #if os(macOS)
            /// The answer the test gives the running Subsonic status read.
            public func oweSubsonic(_ view: BridgeSubsonicView) {
                subsonicState.change { $0 = view }
                subsonic.value?.values.owe(view)
            }

            private static func setDiscogsStatus(
                _ status: BridgeDiscogsTokenStatus,
                in config: inout BridgeConfig
            ) {
                config.discogsTokenStatus = status
                config.discogsUsable =
                    status == .valid || status == .unvalidated
                if let index = config.lookupCatalogs.firstIndex(where: {
                    $0.catalog == .discogs && $0.availability != .off
                }) {
                    config.lookupCatalogs[index].availability =
                        config.discogsUsable ? .on : .notConfigured
                }
                updateCatalogChoices(&config)
            }
        #endif
    }
#endif
