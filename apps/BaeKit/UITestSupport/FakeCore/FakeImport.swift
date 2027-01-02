#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        // One override for each call of the bridge's import object that the
        // tests use.
        // swiftlint:disable type_body_length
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
            /// The candidates a pane opens, and what its commands write.
            public let candidates: FakeImportCandidates
            public let folderCalls = CallLog<FolderCall>()
            public let separate = Recorded<(@Sendable (Data) throws -> Void)?>(
                nil
            )
            /// The release a combined folder reads as.
            public let combine = Recorded<
                (@Sendable (BridgeFolderReleaseDecisionKey) throws -> Data)?
            >(nil)
            public let invalidCandidates = Recorded<
                [Data: BridgeInvalidCandidate]
            >([:])
            /// The pictures and the other files of the folders that failed
            /// validation, by candidate key. A folder with no entry holds none.
            public let invalidImages = Recorded<[Data: BridgeCandidateImages]>(
                [:]
            )
            public let invalidFiles = Recorded<
                [Data: BridgeInvalidCandidateFiles]
            >([:])
            private let invalidFileReads =
                CallLog<FakeInvalidCandidateFilesRead>()
            /// What a folder's lightbox reads for each picture it asks for.
            public let folderImages = Recorded<
                (@Sendable (BridgeFolderImagesRequest) -> BridgeFolderImages)?
            >(nil)
            /// The text each folder document reads as, by file id.
            public let documents = Recorded<[String: String]>([:])
            /// The folders each candidate is read from, by candidate key.
            public let sourceFolders = Recorded<[Data: [Data]]>([:])
            private let folderReads = CallLog<FakeFolderScans>()
            /// The stream the app last opened of each running import's percent,
            /// which a test feeds.
            public let importPercents =
                Recorded<FakeImportFastValueStream?>(nil)
            /// The streams the app opened of how far each folder scan has
            /// got, which a test feeds together.
            public let folderScanCounts =
                Recorded<[FakeImportFastValueStream]>([])
            public let folderChange = Recorded<
                (@Sendable (FolderAction, Data) throws -> BridgeFolderScans)?
            >(nil)
            public let folders = Recorded(
                BridgeFolderScans(
                    statuses: [],
                    hasProblem: false,
                    scanning: false
                )
            )

            /// How a lookup of a candidate's catalog pictures fails, when the
            /// test says it does.
            public let candidateCoverRefreshFailure = Recorded<BridgeError?>(
                nil
            )

            /// How core refuses *Cancel identification*, when the test says it
            /// does.
            public let cancelIdentificationFailure = Recorded<BridgeError?>(nil)

            /// How core refuses *Cancel all* of the imports, when the test says
            /// it does.
            public let cancelAllImportsFailure = Recorded<BridgeError?>(nil)

            /// How core refuses to identify a folder again, when the test says
            /// it does.
            public let rerunIdentifyFailure = Recorded<BridgeError?>(nil)

            private let applyStepReads = CallLog<FakeCatalogApplyStepRead>()
            private let countReads = CallLog<FakeImportCounts>()
            private let counts = Recorded(
                BridgeImportCounts(
                    identified: 0,
                    admitted: 0,
                    identifiedFraction: 0,
                    importsInFlight: 0
                )
            )
            private let scanningReads = CallLog<FakeScanningFolders>()
            private let scanningFolders = Recorded<[BridgeScanningFolder]>([])

            private let pictureBytes: Data?
            private let releaseCoverRefresh = Recorded<String?>(nil)

            public init(line: OwedAnswers, pictureBytes: Data?) {
                self.line = line
                self.pictureBytes = pictureBytes
                list = FakeImportList(line: line)
                candidateSearch = FakeCandidateSearch(line: line)
                candidates = FakeImportCandidates(line: line)
                super.init(noHandle: BridgeImport.NoHandle())
            }

            func seedReleaseCoverRefresh(releaseId: String) {
                releaseCoverRefresh.change { $0 = releaseId }
            }

            public override func refreshReleaseCovers(releaseId: String)
                async throws
            {
                try await line.cancellableWrite(
                    "refreshReleaseCovers",
                    releaseId
                ) {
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
                slot: BridgePictureSlot
            ) -> String {
                let copies = image.downscaled.map { "\($0.url)@\($0.maxEdge)" }
                    .joined(separator: ", ")
                return "\(image.url), [\(copies)], \(slot)"
            }

            public override func fetchRemoteImageBytes(
                image: BridgeRemoteImageSet,
                slot: BridgePictureSlot
            ) async throws -> Data? {
                try await line.cancellableRead(
                    OwedAnswers.ImageFetch.fetchRemoteImageBytes.rawValue,
                    Self.remoteImageArguments(image: image, slot: slot)
                ) {
                    try pictureData(for: image.url)
                }
            }

            public override func picture(
                source: BridgeCoverImageSource,
                slot: BridgePictureSlot,
                turn: BridgePictureTurnSignal
            ) async throws -> Data {
                try await line.cancellableRead(
                    OwedAnswers.ImageFetch.picture.rawValue,
                    "\(source), \(slot), \(turn.turn())"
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

            public override func addWatchedFolder(path: Data) async throws {
                try await line.cancellableWrite(
                    "import.addWatchedFolder",
                    path.base64EncodedString()
                ) {}
            }

            public override func combineFolder(
                key: BridgeFolderReleaseDecisionKey
            ) async throws -> Data {
                try await line.cancellableWrite(
                    "import.combineFolder",
                    "\(key)"
                ) {
                    guard let answer = combine.value else {
                        throw line.fail(
                            "The fake has no answer for combining the folder."
                        )
                    }
                    return try answer(key)
                }
            }

            public override func separateCandidate(key: Data) async throws {
                try await line.cancellableWrite(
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

            public override func candidateSourceFolders(key: Data) async throws
                -> [Data]
            {
                try await line.cancellableCall(
                    "import.candidateSourceFolders",
                    key.base64EncodedString()
                ) {
                    guard let folders = sourceFolders.value[key] else {
                        throw BridgeError.Diagnostic(
                            category: .internal,
                            detail:
                                "The fake has no folders for the candidate."
                        )
                    }
                    return folders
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
                    invalidCandidates.value[key]
                        .map { _ in
                            invalidImages.value[key] ?? .init(images: [])
                        }
                }
            }

            public override func subscribeInvalidCandidateFiles()
                -> InvalidCandidateFilesSubscription
            {
                line.record("import.subscribeInvalidCandidateFiles")
                let read = FakeInvalidCandidateFilesRead(line: line) {
                    [self] key in
                    invalidCandidates.value[key]
                        .map { _ in
                            invalidFiles.value[key] ?? .init(files: [])
                        }
                }
                invalidFileReads.record(read)
                return read
            }

            /// Supplies a failed folder's changed files to the reads of its
            /// pane.
            public func deliverInvalidFiles(
                _ files: BridgeInvalidCandidateFiles,
                for key: Data
            ) {
                invalidFiles.change { $0[key] = files }
                for read in invalidFileReads.all { read.changed(key) }
            }

            public override func subscribeFolderImages()
                -> FolderImagesSubscription
            {
                line.record("import.subscribeFolderImages")
                return FakeFolderImagesRead(line: line) { [self] request in
                    guard let answer = folderImages.value else {
                        throw line.fail("The test gave no folder pictures.")
                    }
                    return answer(request)
                }
            }

            public override func readCandidateDocument(
                candidateKey: Data,
                fileId: String
            ) async throws -> String {
                try await line.cancellableRead(
                    "import.readCandidateDocument",
                    "\(candidateKey.base64EncodedString()), \(fileId)"
                ) {
                    guard let text = documents.value[fileId] else {
                        throw line.fail("The test gave no text for \(fileId).")
                    }
                    return text
                }
            }

            public override func subscribeImportCandidateHead()
                -> ImportCandidateHeadSubscription
            {
                line.record("import.subscribeImportCandidateHead")
                return FakeImportCandidateReads.Head(candidates)
            }

            public override func subscribeImportCandidateSummary()
                -> ImportCandidateSummarySubscription
            {
                line.record("import.subscribeImportCandidateSummary")
                return FakeImportCandidateReads.Summary(candidates)
            }

            public override func subscribeImportCandidateAlbumArtists()
                -> ImportCandidateAlbumArtistsSubscription
            {
                line.record("import.subscribeImportCandidateAlbumArtists")
                return FakeImportCandidateReads.AlbumArtists(candidates)
            }

            public override func subscribeImportCandidateTracks()
                -> ImportCandidateTracksSubscription
            {
                line.record("import.subscribeImportCandidateTracks")
                return FakeImportCandidateReads.Tracks(candidates)
            }

            public override func subscribeImportCandidateFiles()
                -> ImportCandidateFilesSubscription
            {
                line.record("import.subscribeImportCandidateFiles")
                return FakeImportCandidateReads.Files(candidates)
            }

            public override func subscribeImportCandidateImages()
                -> ImportCandidateImagesSubscription
            {
                line.record("import.subscribeImportCandidateImages")
                return FakeImportCandidateReads.Images(candidates)
            }

            public override func subscribeImportCandidateFiledAlbum()
                -> ImportCandidateFiledAlbumSubscription
            {
                line.record("import.subscribeImportCandidateFiledAlbum")
                return FakeImportCandidateReads.FiledAlbum(candidates)
            }

            public override func subscribeImportCandidateLeftOut()
                -> ImportCandidateLeftOutSubscription
            {
                line.record("import.subscribeImportCandidateLeftOut")
                return FakeImportCandidateReads.LeftOut(candidates)
            }

            public override func subscribeSheetLineChoices()
                -> SheetLineChoicesSubscription
            {
                line.record("import.subscribeSheetLineChoices")
                return FakeSheetLineChoicesRead(candidates)
            }

            public override func subscribeCoverGallery()
                -> CoverGallerySubscription
            {
                line.record("import.subscribeCoverGallery")
                return FakeCoverGalleryRead(candidates, line: line)
            }

            /// The covers the test set for the picker are what the fetch
            /// stores, so the fetch changes nothing the picker reads.
            public override func refreshCandidateCovers(candidateKey: Data)
                async throws
            {
                try await line.cancellableWrite(
                    "import.refreshCandidateCovers",
                    candidateKey.base64EncodedString()
                ) {
                    if let failure = candidateCoverRefreshFailure.value {
                        throw failure
                    }
                    guard candidates.gallery.value != nil else {
                        throw line.fail(
                            "The test gave no covers for \(candidateKey.base64EncodedString())."
                        )
                    }
                }
            }

            public override func identifyAutomatically(candidateKey: Data)
                async throws
            {
                try await line.cancellableWrite(
                    "import.identifyAutomatically",
                    candidateKey.base64EncodedString()
                ) {}
            }

            public override func catalogApply() -> BridgeCatalogApply {
                line.record("import.catalogApply")
                return FakeCatalogApply()
            }

            public override func subscribeCatalogApplyStep(
                apply: BridgeCatalogApply
            ) -> CatalogApplyStepSubscription {
                line.record("import.subscribeCatalogApplyStep")
                let read = FakeCatalogApplyStepRead(line: line)
                applyStepReads.record(read)
                return read
            }

            /// The reads of each apply's step owe `step`.
            public func owe(applyStep step: BridgeCatalogApplyStep?) {
                for read in applyStepReads.all { read.owe(step) }
            }

            public override func selectCandidateRelease(
                candidateKey: Data,
                link: BridgePressingLink,
                apply: BridgeCatalogApply?
            ) async throws -> BridgePaneOutcome {
                try await candidates.run(
                    .selectRelease(link),
                    on: candidateKey,
                    calling: "import.selectCandidateRelease",
                    ", \(link)"
                )
                return .done
            }

            public override func setCandidateEditField(
                candidateKey: Data,
                field: BridgeCandidateEditField,
                value: String
            ) async throws {
                try await candidates.run(
                    .setEditField(field, value),
                    on: candidateKey,
                    calling: "import.setCandidateEditField",
                    ", \(field), \(value)"
                )
            }

            public override func changeCandidateLabels(
                candidateKey: Data,
                changes: [BridgeLabelChange]
            ) async throws {
                try await candidates.run(
                    .changeLabels(changes),
                    on: candidateKey,
                    calling: "import.changeCandidateLabels",
                    ", \(changes)"
                )
            }

            public override func editCandidateAlbumPeople(
                candidateKey: Data,
                edit: BridgeCreditsEdit
            ) async throws {
                try await candidates.run(
                    .editAlbumPeople(edit),
                    on: candidateKey,
                    calling: "import.editCandidateAlbumPeople",
                    ", \(edit)"
                )
            }

            public override func changeCandidateTrack(
                candidateKey: Data,
                trackId: String,
                file: BridgeAudioFile?,
                change: BridgeTrackChange
            ) async throws {
                try await candidates.run(
                    .changeTrack(trackId, change),
                    on: candidateKey,
                    calling: "import.changeCandidateTrack",
                    ", \(trackId), \(String(describing: file)), \(change)"
                )
            }

            public override func setCandidateCover(
                candidateKey: Data,
                cover: BridgeCoverSelection
            ) async throws {
                try await candidates.run(
                    .setCover(cover),
                    on: candidateKey,
                    calling: "import.setCandidateCover",
                    ", \(cover)"
                )
            }

            public override func setSheetPlace(
                candidateKey: Data,
                sheetFileId: String,
                place: BridgeSheetPlace
            ) async throws {
                try await candidates.run(
                    .setSheetPlace(sheetFileId, place),
                    on: candidateKey,
                    calling: "import.setSheetPlace",
                    ", \(sheetFileId), \(place)"
                )
            }

            public override func setSheetBinding(
                candidateKey: Data,
                sheetFileId: String,
                fileReference: String,
                audioFileId: String?
            ) async throws {
                try await candidates.run(
                    .setSheetBinding(sheetFileId, fileReference, audioFileId),
                    on: candidateKey,
                    calling: "import.setSheetBinding",
                    ", \(sheetFileId), \(fileReference), \(String(describing: audioFileId))"
                )
            }

            public override func unlinkCandidateRelease(candidateKey: Data)
                async throws -> BridgePaneOutcome
            {
                try await candidates.run(
                    .unlinkRelease,
                    on: candidateKey,
                    calling: "import.unlinkCandidateRelease",
                    ""
                )
                return candidates.paneOutcome.value
            }

            public override func clearCandidateMetadata(candidateKey: Data)
                async throws -> UInt64
            {
                try await candidates.run(
                    .clearMetadata,
                    on: candidateKey,
                    calling: "import.clearCandidateMetadata",
                    ""
                )
                return 1
            }

            public override func readCandidateFileTags(candidateKey: Data)
                async throws -> BridgePaneOutcome
            {
                try await candidates.run(
                    .readFileTags,
                    on: candidateKey,
                    calling: "import.readCandidateFileTags",
                    ""
                )
                return candidates.paneOutcome.value
            }

            public override func keepCandidateDraft(candidateKey: Data)
                async throws -> BridgePaneOutcome
            {
                try await candidates.run(
                    .keepOwnDraft,
                    on: candidateKey,
                    calling: "import.keepCandidateDraft",
                    ""
                )
                return candidates.paneOutcome.value
            }

            public override func retryCandidateCover(candidateKey: Data)
                async throws -> BridgePaneOutcome
            {
                try await candidates.run(
                    .retryCover,
                    on: candidateKey,
                    calling: "import.retryCandidateCover",
                    ""
                )
                return candidates.paneOutcome.value
            }

            public override func linkCandidateSharedAlbum(candidateKey: Data)
                async throws -> BridgePaneOutcome
            {
                try await candidates.run(
                    .linkSharedAlbum,
                    on: candidateKey,
                    calling: "import.linkCandidateSharedAlbum",
                    ""
                )
                return candidates.paneOutcome.value
            }

            public override func startImport(candidateKey: Data) async throws
                -> BridgePaneOutcome
            {
                try await candidates.run(
                    .startImport,
                    on: candidateKey,
                    calling: "import.startImport",
                    ""
                )
                return .done
            }

            public override func feedImportPercents() -> ImportFastValueStream {
                let stream = FakeImportFastValueStream(line: line)
                importPercents.change { $0 = stream }
                return stream
            }

            public override func feedFolderScanCounts() -> ImportFastValueStream
            {
                let stream = FakeImportFastValueStream(line: line)
                folderScanCounts.change { $0.append(stream) }
                return stream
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
                try await line.cancellableWrite(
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
                    publishFolders(try answer(action, path))
                }
            }

            /// Makes `scans` the folders' scans, and owes them to each read
            /// of them.
            private func publishFolders(_ scans: BridgeFolderScans) {
                folders.change { $0 = scans }
                for read in folderReads.all { read.values.owe(scans) }
            }

            public override func subscribeScanningFolders()
                -> ScanningFoldersSubscription
            {
                let read = FakeScanningFolders(line: line)
                scanningReads.record(read)
                read.values.owe(scanningFolders.value)
                return read
            }

            /// Makes `scans` the folders' scans and `scanning` the folders
            /// being scanned, and owes them to each read of them.
            public func publishScans(
                _ scans: BridgeFolderScans,
                scanning: [BridgeScanningFolder]
            ) {
                publishFolders(scans)
                scanningFolders.change { $0 = scanning }
                for read in scanningReads.all { read.values.owe(scanning) }
            }

            /// Owes each stream of the folder scans' counts `count` as what
            /// the folder at `path` holds now, `nil` once it holds none.
            public func publishFolderScanCount(
                _ count: BridgeFolderScanCount?,
                for path: Data
            ) {
                for stream in folderScanCounts.value {
                    stream.owe([
                        .init(
                            key: path,
                            value: count.map {
                                .folderScanCount(count: $0)
                            }
                        )
                    ])
                }
            }

            /// Makes `next` how far identifications and imports have got,
            /// and owes it to each read of that.
            public func publishCounts(_ next: BridgeImportCounts) {
                counts.change { $0 = next }
                for read in countReads.all { read.values.owe(next) }
            }

            public override func cancelAllIdentification() async throws {
                try await line.cancellableWrite(
                    "import.cancelAllIdentification"
                ) {}
            }

            public override func cancelAllImports() async throws {
                try await line.cancellableWrite("import.cancelAllImports") {
                    if let failure = cancelAllImportsFailure.value {
                        throw failure
                    }
                }
            }

            public override func subscribeImportCounts()
                -> ImportCountsSubscription
            {
                let read = FakeImportCounts(line: line)
                countReads.record(read)
                read.values.owe(counts.value)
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

            public override func retryCandidateSearch(candidateKey: Data)
                async throws
            {
                try await line.cancellableWrite(
                    "import.retryCandidateSearch",
                    candidateKey.base64EncodedString()
                ) {}
            }

            public override func rerunIdentifyForCandidate(candidateKey: Data)
                async throws
            {
                try await line.cancellableWrite(
                    "import.rerunIdentifyForCandidate",
                    candidateKey.base64EncodedString()
                ) {
                    if let failure = rerunIdentifyFailure.value {
                        throw failure
                    }
                }
            }

            public override func cancelCandidateIdentification(
                candidateKey: Data
            ) async throws {
                try await line.cancellableWrite(
                    "import.cancelCandidateIdentification",
                    candidateKey.base64EncodedString()
                ) {
                    if let failure = cancelIdentificationFailure.value {
                        throw failure
                    }
                }
            }

            public override func autoIdentifyRelease(releaseId: String)
                async throws
            {
                try await line.cancellableWrite(
                    "import.autoIdentifyRelease",
                    releaseId
                ) {}
            }

            public override func endReleaseIdentification(releaseId: String)
                async throws
            {
                try await line.cancellableWrite(
                    "import.endReleaseIdentification",
                    releaseId
                ) {}
            }
        }
    // swiftlint:enable type_body_length
    #endif
#endif
