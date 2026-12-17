#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import area answers with an empty library until a test supplies
        /// watched folders and list answers.
        public final class FakeImport: BridgeImport, @unchecked Sendable {
            private let line: OwedAnswers
            public let list: FakeImportList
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

            public override func fetchRemoteImageBytes(
                image: BridgeRemoteImageSet,
                pixels: UInt32
            ) async throws -> Data? {
                try await line.call(
                    OwedAnswers.ImageFetch.fetchRemoteImageBytes.rawValue,
                    "\(image.url), \(pixels)"
                ) {
                    guard let pictureBytes else {
                        throw line.fail(
                            "The test supplied no image for \(image.url)."
                        )
                    }
                    return pictureBytes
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
                    guard let pictureBytes else {
                        throw line.fail(
                            "The test supplied no picture for \(source)."
                        )
                    }
                    return pictureBytes
                }
            }

            public override func feedImportPercents() -> ImportFastValueStream {
                NoopImportFastValueStream(line: line)
            }

            public override func subscribeFolderScans()
                -> FolderScansSubscription
            {
                let read = FakeFolderScans(line: line)
                read.values.owe(folders.value)
                return read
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
        }
    #endif
#endif
