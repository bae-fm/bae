#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// A fake library's settings, membership and invitations.
    public final class FakeSettings: FakeMemberSettings, @unchecked Sendable {
        #if os(macOS)
            private let subsonic = Recorded<SilentSubsonic?>(nil)
            public let subsonicState = Recorded<BridgeSubsonicView?>(nil)
            private let passwordAnswer = Recorded<BridgeSubsonicView?>(nil)
            /// What a save of the password fails with, when a test sets it.
            public let passwordWriteError = Recorded<BridgeError?>(nil)
        #endif

        private let ratingChanged: @Sendable (BridgeRatingTarget) -> Void
        private let restoreCode: BridgeRestoreCodeShare?
        /// The library's name, which a read of it owes as its first value.
        public var libraryName = "Fake Library"
        /// What this device keeps, which a read of it owes as its first value.
        public var deviceStorage: BridgeDeviceStorage?
        /// What a rename of the library fails with, when a test sets it.
        public let renameLibraryError = Recorded<BridgeError?>(nil)
        /// What a choice of a cache limit fails with, when a test sets it.
        public let cacheLimitError = Recorded<BridgeError?>(nil)
        /// What `clearCache` fails with, when a test sets it.
        public let clearCacheError = Recorded<BridgeError?>(nil)
        private let ratingState = Recorded<BridgeRatingSystems?>(nil)
        private let ratingSaveFailureState = Recorded<BridgeError?>(nil)
        private let heartSaveFailureState = Recorded<BridgeError?>(nil)
        let nameReads = CallLog<SilentLibraryName>()
        let storageReads = CallLog<FakeDeviceStorage>()
        let ratingReads = CallLog<FakeRatingSystems>()
        let recordedStorageReads = CallLog<SilentRecordedStorage>()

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
            self.restoreCode = restoreCode
            self.ratingChanged = ratingChanged
            super
                .init(
                    line: line,
                    people: people,
                    libraryId: libraryId,
                    seed: seed
                )
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "FakeSettings requires an answer line and a rating callback."
            )
        }

        public override func getRecordedStorage() async throws
            -> BridgeRecordedStorage
        {
            try await line.read("getRecordedStorage") {
                LibrarySessionSeed.fake.recordedStorage
            }
        }

        public override func setRating(
            target: BridgeRatingTarget,
            stars: BridgeStars?
        ) async throws {
            try await line.cancellableWrite(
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
            try await line.write("setHearted", "\(target), \(hearted)") {
                if let failure = self.heartSaveFailure { throw failure }
                ratingChanged(target)
            }
        }

        #if os(macOS)
            public override func setSubsonicEnabled(enabled: Bool)
                async throws
            {
                try await line.cancellableWrite(
                    "setSubsonicEnabled",
                    "\(enabled)"
                ) {
                    updateConfig { $0.subsonic.enabled = enabled }
                }
            }

            public override func setSubsonicPort(port: UInt32)
                async throws
            {
                try await line.cancellableWrite("setSubsonicPort", "\(port)") {
                    updateConfig { $0.subsonic.port = port }
                }
            }

            public override func setSubsonicUsername(username: String)
                async throws
            {
                try await line.cancellableWrite(
                    "setSubsonicUsername",
                    "\(username)"
                ) {
                    updateConfig { $0.subsonic.username = username }
                }
            }

            public override func setSubsonicNetwork(
                network: BridgeSubsonicNetwork
            )
                async throws
            {
                try await line.cancellableWrite(
                    "setSubsonicNetwork",
                    "\(network)"
                ) {
                    updateConfig { $0.subsonic.network = network }
                }
            }

            public override func setSubsonicPassword(password: String)
                async throws
            {
                try await line.cancellableCall("setSubsonicPassword", password) {
                    if let error = passwordWriteError.value { throw error }
                    guard let answer = passwordAnswer.value else {
                        throw line.fail(
                            "The test gave no answer for setSubsonicPassword"
                        )
                    }
                    oweSubsonic(answer)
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
            let read = SilentRecordedStorage(line: line)
            recordedStorageReads.record(read)
            return read
        }

        public override func subscribeLibraryName() -> LibraryNameSubscription {
            record("libraryName")
            let read = SilentLibraryName(line: line)
            read.values.owe(libraryName)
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
            try await line.write("setRatingSystem", "\(items), \(system)") {
                if let failure = self.ratingSaveFailure { throw failure }
                self.changeRatingSystem(for: items, to: system)
            }
        }

        public override func libraryName() async throws -> String {
            try await line.cancellableCall("libraryName") { libraryName }
        }

        /// The library takes `name`, as a rename or a sync gives it one, and
        /// each open read of the name owes it.
        public func takeLibraryName(_ name: String) {
            libraryName = name
            for read in nameReads.all { read.values.owe(name) }
        }

        /// Each open read of the name owes a failure with `error`.
        public func failLibraryName(_ error: any Error) {
            for read in nameReads.all { read.values.owe(failure: error) }
        }

        public override func renameLibrary(name: String) async throws {
            try await write(
                "renameLibrary",
                name,
                failing: renameLibraryError
            ) {
                takeLibraryName(name)
            }
        }

        public override func generateRestoreCode() async throws
            -> BridgeRestoreCodeShare
        {
            guard let restoreCode else {
                preconditionFailure(
                    "the fake core has no restore code for this library"
                )
            }
            return try await line.cancellableCall("generateRestoreCode") {
                restoreCode
            }
        }

        public override func clearCache() async throws {
            try await line.cancellableWrite("clearCache") { [clearCacheError] in
                if let error = clearCacheError.value { throw error }
            }
        }

        public override func setCacheLimit(choice: BridgeCacheLimitChoice)
            async throws
        {
            try await write(
                "setCacheLimit",
                "\(choice)",
                failing: cacheLimitError
            ) {}
        }

        public override func deleteDataFromBeforeReset() async throws {
            try await line.cancellableWrite("deleteDataFromBeforeReset") {}
        }
    }

    extension FakeSettings {
        #if os(macOS)
            /// Publish this status when the person saves a password.
            public func answerPassword(with view: BridgeSubsonicView) {
                passwordAnswer.change { $0 = view }
            }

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

        /// The error `setRatingSystem` answers with instead of saving.
        public var ratingSaveFailure: BridgeError? {
            get { ratingSaveFailureState.value }
            set { ratingSaveFailureState.change { $0 = newValue } }
        }

        /// The error `setHearted` answers with instead of saving.
        public var heartSaveFailure: BridgeError? {
            get { heartSaveFailureState.value }
            set { heartSaveFailureState.change { $0 = newValue } }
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
