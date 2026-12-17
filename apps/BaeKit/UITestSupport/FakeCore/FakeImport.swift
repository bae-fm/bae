#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import area of a launched library with nothing to import: no
        /// watched folder, no candidate, no scan. Each read the app opens as it
        /// starts owes that state as its first value.
        public final class FakeImport: BridgeImport, @unchecked Sendable {
            private let line: OwedAnswers
            private let pictureBytes: Data?
            private let releaseCoverRefresh: Set<String>

            public init(
                line: OwedAnswers,
                pictureBytes: Data?,
                releaseCoverRefresh: Set<String> = []
            ) {
                self.line = line
                self.pictureBytes = pictureBytes
                self.releaseCoverRefresh = releaseCoverRefresh
                super.init(noHandle: BridgeImport.NoHandle())
            }

            public override func refreshReleaseCovers(releaseId: String)
                async throws
            {
                try await line.call("refreshReleaseCovers", releaseId) {
                    guard releaseCoverRefresh.contains(releaseId) else {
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
                FakeImportList(line: line)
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
                read.values.owe(
                    BridgeFolderScans(
                        statuses: [],
                        hasProblem: false,
                        scanning: false,
                        alerts: []
                    )
                )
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
