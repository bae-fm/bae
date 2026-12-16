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

            public init(line: OwedAnswers) {
                self.line = line
                super.init(noHandle: BridgeImport.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake area is made by init(line:)")
            }

            public override func importList() -> ImportList {
                FakeImportList(line: line)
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
