#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import area answers with an empty library until a test supplies
        /// watched folders and list answers.
        public final class FakeImport: BridgeImport, @unchecked Sendable {
            public enum FolderAction: String, Sendable {
                case refreshWatchedFolder
                case removeWatchedFolder
            }

            public struct FolderCall: Equatable, Sendable {
                public let action: FolderAction
                public let path: Data

                public init(action: FolderAction, path: Data) {
                    self.action = action
                    self.path = path
                }
            }

            private let line: OwedAnswers
            public let list: FakeImportList
            /// The catalog search of each candidate key.
            public let candidateSearch: FakeCandidateSearch
            public let folderCalls = CallLog<FolderCall>()
            public let separate = Recorded<(@Sendable (Data) throws -> Void)?>(
                nil
            )
            public let invalidCandidates = Recorded<
                [Data: BridgeInvalidCandidate]
            >([:])
            private let folderReads = CallLog<FakeFolderScans>()
            public let folderChange = Recorded<
                (@Sendable (FolderAction, Data) throws -> BridgeFolderScans)?
            >(nil)
            public let folders = Recorded(
                BridgeFolderScans(
                    statuses: [],
                    hasProblem: false,
                    scanning: false,
                    alerts: []
                )
            )

            private let pictureBytes: Data?
            private let releaseCoverRefresh = Recorded<String?>(nil)

            public init(line: OwedAnswers, pictureBytes: Data?) {
                self.line = line
                self.pictureBytes = pictureBytes
                list = FakeImportList(line: line)
                candidateSearch = FakeCandidateSearch(line: line)
                super.init(noHandle: BridgeImport.NoHandle())
            }

            func seedReleaseCoverRefresh(releaseId: String) {
                releaseCoverRefresh.change { $0 = releaseId }
            }

            public override func refreshReleaseCovers(releaseId: String)
                async throws
            {
                try await line.call("refreshReleaseCovers", releaseId) {
                    guard releaseCoverRefresh.value == releaseId else {
                        throw line.fail(
                            "The test supplied no cover refresh answer for \(releaseId)."
                        )
                    }
                }
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake area is made by init(line:)")
            }

            public override func importList() -> ImportList {
                list
            }

            public static func remoteImageArguments(
                image: BridgeRemoteImageSet,
                pixels: UInt32
            ) -> String {
                let copies = image.downscaled.map { "\($0.url)@\($0.maxEdge)" }
                    .joined(separator: ", ")
                return "\(image.url), [\(copies)], \(pixels)"
            }

            public override func fetchRemoteImageBytes(
                image: BridgeRemoteImageSet,
                pixels: UInt32
            ) async throws -> Data? {
                try await line.call(
                    OwedAnswers.ImageFetch.fetchRemoteImageBytes.rawValue,
                    Self.remoteImageArguments(image: image, pixels: pixels)
                ) {
                    try pictureData(for: image.url)
                }
            }

            public override func picture(
                source: BridgeCoverImageSource,
                pixels: UInt32,
                turn: BridgePictureTurnSignal
            ) async throws -> Data {
                try await line.call(
                    OwedAnswers.ImageFetch.picture.rawValue,
                    "\(source), \(pixels), \(turn.turn())"
                ) {
                    try pictureData(for: String(describing: source))
                }
            }

            private func pictureData(for source: String) throws -> Data {
                guard let pictureBytes else {
                    throw line.fail(
                        "The test supplied no picture for \(source)."
                    )
                }
                return pictureBytes
            }

            public override func separateCandidate(key: Data) async throws {
                try await line.call(
                    "import.separateCandidate",
                    key.base64EncodedString()
                ) {
                    guard let answer = separate.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake has no answer for separating the candidate."
                        )
                    }
                    try answer(key)
                }
            }

            public override func subscribeInvalidCandidateHead()
                -> InvalidCandidateHeadSubscription
            {
                line.record("import.subscribeInvalidCandidateHead")
                return FakeInvalidCandidateHeadRead(line: line) { [self] key in
                    invalidCandidates.value[key]
                }
            }

            public override func subscribeInvalidCandidateImages()
                -> InvalidCandidateImagesSubscription
            {
                line.record("import.subscribeInvalidCandidateImages")
                return FakeInvalidCandidateImagesRead(line: line) {
                    [self] key in
                    invalidCandidates.value[key].map { _ in .init(images: []) }
                }
            }

            public override func subscribeInvalidCandidateFiles()
                -> InvalidCandidateFilesSubscription
            {
                line.record("import.subscribeInvalidCandidateFiles")
                return FakeInvalidCandidateFilesRead(line: line) { [self] key in
                    invalidCandidates.value[key].map { _ in .init(files: []) }
                }
            }

            public override func feedImportPercents() -> ImportFastValueStream {
                NoopImportFastValueStream(line: line)
            }

            public override func subscribeFolderScans()
                -> FolderScansSubscription
            {
                let read = FakeFolderScans(line: line)
                folderReads.record(read)
                read.values.owe(folders.value)
                return read
            }

            public override func refreshWatchedFolder(path: Data) async throws {
                try await changeFolder(.refreshWatchedFolder, path: path)
            }

            public override func removeWatchedFolder(path: Data) async throws {
                try await changeFolder(.removeWatchedFolder, path: path)
            }

            private func changeFolder(_ action: FolderAction, path: Data)
                async throws
            {
                try await line.call(
                    "import.\(action.rawValue)",
                    path.base64EncodedString()
                ) {
                    folderCalls.record(.init(action: action, path: path))
                    guard let answer = folderChange.value else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake has no answer for \(action.rawValue)."
                        )
                    }
                    let scans = try answer(action, path)
                    folders.change { $0 = scans }
                    for read in folderReads.all { read.values.owe(scans) }
                }
            }

            public override func subscribeScanningFolders()
                -> ScanningFoldersSubscription
            {
                let read = FakeScanningFolders(line: line)
                read.values.owe([])
                return read
            }

            public override func subscribeImportCounts()
                -> ImportCountsSubscription
            {
                let read = FakeImportCounts(line: line)
                read.values.owe(
                    BridgeImportCounts(
                        identified: 0,
                        admitted: 0,
                        importsInFlight: 0
                    )
                )
                return read
            }

            public override func subscribeCandidateRuntime(candidateKey: Data)
                -> CandidateRuntimeSubscription
            {
                candidateSearch.runtime(candidateKey)
            }

            public override func subscribeCandidateCards(candidateKey: Data)
                -> CandidateCardsSubscription
            {
                candidateSearch.identifyCards(candidateKey)
            }

            public override func subscribeCandidateSearchHead(
                candidateKey: Data
            ) -> CandidateSearchHeadSubscription {
                candidateSearch.head(candidateKey)
            }

            public override func subscribeCandidateSearchSources(
                candidateKey: Data
            ) -> CandidateSearchSourcesSubscription {
                candidateSearch.searchSources(candidateKey)
            }

            public override func subscribeCandidateSearchCards(
                candidateKey: Data
            ) -> CandidateSearchCardsSubscription {
                candidateSearch.searchCards(candidateKey)
            }

            public override func startCandidateSearch(
                candidateKey: Data,
                query: BridgeSearchQuery
            ) async throws {
                try await candidateSearch.start(candidateKey, query)
            }

            public override func autoIdentifyRelease(releaseId: String)
                async throws
            {
                try await line.call("import.autoIdentifyRelease", releaseId) {}
            }

            public override func endReleaseIdentification(releaseId: String)
                async throws
            {
                try await line.call(
                    "import.endReleaseIdentification",
                    releaseId
                ) {}
            }
        }
    #endif
#endif
