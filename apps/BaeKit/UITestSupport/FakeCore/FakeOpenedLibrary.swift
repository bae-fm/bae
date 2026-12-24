#if DEBUG
    import BaeKit

    /// The open store a fake host's call hands back, whose library `id`
    /// opens with no albums.
    public final class FakeOpenedLibrary: OpenedLibrary, @unchecked Sendable {
        private let id: String
        private let line: OwedAnswers

        public init(id: String, line: OwedAnswers) {
            self.id = id
            self.line = line
            super.init(noHandle: OpenedLibrary.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake library is made by init(id:line:)")
        }

        public override func libraryId() -> String { id }

        public override func open(restorePlayback: Bool) throws -> AppHandle {
            line.record("openOpenedLibrary", "\(restorePlayback)")
            return FakeAppHandle(line: line, albumRows: [], libraryId: id)
        }
    }
#endif
