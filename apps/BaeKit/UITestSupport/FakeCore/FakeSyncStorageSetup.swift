#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The calls of a `FakeSync` that connect the library to its cloud storage:
    /// the storage setups, the sign-ins, the folder lists and the S3 key.
    public class FakeSyncStorageSetup: BridgeSync, @unchecked Sendable {
        let line: OwedAnswers
        /// Whether the person cancelled the storage setup that runs; an S3
        /// setup's call then ends cancelled.
        private let setupCancelled = Recorded<Bool>(false)

        public init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeSync.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:)")
        }

        /// What replacing the S3 key answers.
        public var accessKeyOutcome: BridgeAccessKeyOutcome = .saved(
            replaced: nil
        )

        public override func useAccessKey(
            accessKeyId: String,
            secretAccessKey: String,
            cancellation: BridgeCancellation
        ) async throws -> BridgeAccessKeyOutcome {
            try await line.cancellableWrite(
                "useAccessKey",
                "\(accessKeyId), \(secretAccessKey)"
            ) {
                accessKeyOutcome
            }
        }

        /// The step each storage setup reports as it starts, none when a
        /// test sets none.
        public var setupStep: BridgeStorageSetupProgress?

        /// What a storage setup fails with, when a test sets it.
        public let setupError = Recorded<BridgeError?>(nil)

        /// The connections the S3 setups were given, their secrets included.
        public let savedConfigs = CallLog<BridgeSaveSyncConfig>()

        public override func newStorageSetupRun() -> BridgeStorageSetupRun {
            setupCancelled.change { $0 = false }
            return FakeStorageSetupRun(line: line, reporting: setupStep)
        }

        public override func cancelStorageSetup() -> BridgeSetupCancellation {
            line.record("cancelStorageSetup")
            setupCancelled.change { $0 = true }
            return .undoing
        }

        /// A storage setup on S3, which connects the bucket the form names.
        public override func saveSyncConfig(
            configData: BridgeSaveSyncConfig,
            setup: BridgeStorageSetupRun?
        ) async throws -> BridgeStorageSetup {
            savedConfigs.record(configData)
            return try await line.cancellableWrite(
                "saveSyncConfig",
                "\(configData.bucket), \(configData.region), \(configData.accessKey)"
            ) {
                if setupCancelled.value { throw BridgeError.Cancelled }
                if let error = setupError.value { throw error }
                return BridgeStorageSetup(
                    location: .s3(
                        bucket: configData.bucket,
                        region: configData.region,
                        endpoint: configData.endpoint,
                        profile: nil
                    ),
                    restoreCode: "SETU-PCOD-E001"
                )
            }
        }

        #if os(macOS)
            /// The setup that makes this Mac the computer that keeps the library.
            public override func keepLibraryHere(setup: BridgeStorageSetupRun?)
                async throws -> BridgeStorageLocation
            {
                try await line.cancellableWrite("keepLibraryHere") {
                    if setupCancelled.value { throw BridgeError.Cancelled }
                    if let error = setupError.value { throw error }
                    return .ownComputer(computer: nil)
                }
            }
        #endif

        /// A sign-in that reconnects the recorded storage, which the app may
        /// cancel as it cancels core's.
        public override func signInAgain(setup: BridgeStorageSetupRun?)
            async throws -> BridgeStorageSetup
        {
            try await line.cancellableWrite("signInAgain") {
                if let error = signInError.value { throw error }
                return BridgeStorageSetup(
                    location: .dropbox(
                        location: .appFolder,
                        accountLabel: nil,
                        folderLabel: nil
                    ),
                    restoreCode: "SETU-PCOD-E001"
                )
            }
        }

        /// What a sign-in fails with, a provider's or the one to the recorded
        /// storage, when a test sets it.
        public let signInError = Recorded<BridgeError?>(nil)

        /// A provider's sign-in, which the app may cancel as it cancels
        /// core's.
        public override func signIn(provider: BridgeCloudProvider) async throws
        {
            try await line.cancellableWrite("signIn", "\(provider)") {
                if let error = signInError.value { throw error }
            }
        }

        /// The Dropbox shared folders the signed-in account has.
        public var sharedFolders: [BridgeStorageFolder] = []

        /// What listing the shared folders fails with, when a test sets it.
        public let sharedFoldersError = Recorded<BridgeError?>(nil)

        public override func dropboxSharedFolders() async throws
            -> [BridgeStorageFolder]
        {
            try await line.cancellableCall("dropboxSharedFolders") {
                if let error = sharedFoldersError.value { throw error }
                return sharedFolders
            }
        }

        /// The top folder of the signed-in account's OneDrive.
        public var oneDriveTop: BridgeStorageFolder?

        /// What listing each OneDrive folder's folders answers, by the
        /// folder's location.
        public var oneDriveFolderLists:
            [BridgeStorageLocation: Result<[BridgeStorageFolder], BridgeError>] =
                [:]

        public override func onedriveRoot() async throws -> BridgeStorageFolder
        {
            guard let oneDriveTop else {
                preconditionFailure("the fake core has no OneDrive")
            }
            return try await line.cancellableCall("onedriveRoot") {
                oneDriveTop
            }
        }

        public override func onedriveFolders(parent: BridgeStorageLocation)
            async throws -> [BridgeStorageFolder]
        {
            guard let answer = oneDriveFolderLists[parent] else {
                preconditionFailure(
                    "the fake OneDrive lists nothing for \(parent)"
                )
            }
            return try await line.cancellableCall(
                "onedriveFolders",
                "\(parent)"
            ) {
                try answer.get()
            }
        }

        /// A setup that connects the location the person chose.
        public override func setupOauthStorage(
            location: BridgeStorageLocation,
            setup: BridgeStorageSetupRun?
        ) async throws -> BridgeStorageSetup {
            try await line.cancellableWrite("setupOauthStorage", "\(location)")
            {
                if let error = setupError.value { throw error }
                return BridgeStorageSetup(
                    location: location,
                    restoreCode: "SETU-PCOD-E001"
                )
            }
        }
    }
#endif
