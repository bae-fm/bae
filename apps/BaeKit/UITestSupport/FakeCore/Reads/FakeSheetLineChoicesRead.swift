#if DEBUG && os(macOS)
    import BaeKit

    /// The choices of the FILE line an open menu lists, as the test set them
    /// for that line.
    final class FakeSheetLineChoicesRead: SheetLineChoicesSubscription,
        @unchecked Sendable
    {
        private let read:
            SelectedRead<BridgeSheetLineId, BridgeSheetLineChoicesSnapshot>

        init(_ candidates: FakeImportCandidates) {
            read = candidates.sheetLineChoices()
            super.init(noHandle: SheetLineChoicesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(_:)")
        }

        override func setId(id: BridgeSheetLineId) throws {
            read.setId(id)
        }

        override func next() async throws -> BridgeSheetLineChoicesSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
