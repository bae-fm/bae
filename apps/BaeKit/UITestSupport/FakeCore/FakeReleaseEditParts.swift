#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore

    private final class ReleaseEditPartRead<Value: Sendable>: Sendable {
        private let line: OwedAnswers
        private let part: FakeReleaseEditSnapshot.Part
        private let answer: KeyPath<FakeReleaseEditSnapshot, Value> & Sendable
        private let values: PullQueue<Value>
        private let started = Recorded(false)

        init(
            line: OwedAnswers,
            part: FakeReleaseEditSnapshot.Part,
            answer: KeyPath<FakeReleaseEditSnapshot, Value> & Sendable
        ) {
            self.line = line
            self.part = part
            self.answer = answer
            values = PullQueue(line: line, name: "releaseEdit.\(part)")
        }

        func set(_ form: BridgeReleaseEditForm) {
            guard let form = form as? FakeReleaseEditForm else {
                preconditionFailure("The fake editor read needs a fake form.")
            }
            line.record("releaseEdit.\(part).setForm", form.releaseId())
            started.change { started in
                if !started || form.snapshot.changedParts.contains(part) {
                    values.owe(form.snapshot[keyPath: answer])
                }
                started = true
            }
        }

        func next() async throws -> Value { try await values.next() }
        func cancel() { values.cancel() }
        func publish(_ answer: Value) { values.owe(answer) }
    }

    final class FakeReleaseEditHeadRead: ReleaseEditHeadSubscription,
        @unchecked Sendable
    {
        private let read: ReleaseEditPartRead<BridgeReleaseEditHead?>

        init(line: OwedAnswers) {
            read = ReleaseEditPartRead(line: line, part: .head, answer: \.head)
            super.init(noHandle: ReleaseEditHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editor read needs an answer queue.")
        }

        override func setForm(form: BridgeReleaseEditForm) throws {
            read.set(form)
        }
        override func next() async throws -> BridgeReleaseEditHead? {
            try await read.next()
        }
        override func cancel() async throws { read.cancel() }
        func publish(_ head: BridgeReleaseEditHead) { read.publish(head) }
    }

    final class FakeReleaseEditAlbumArtistsRead:
        ReleaseEditAlbumArtistsSubscription, @unchecked Sendable
    {
        private let read: ReleaseEditPartRead<BridgeArtistField?>

        init(line: OwedAnswers) {
            read = ReleaseEditPartRead(
                line: line,
                part: .albumArtists,
                answer: \.albumArtists
            )
            super.init(noHandle: ReleaseEditAlbumArtistsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editor read needs an answer queue.")
        }

        override func setForm(form: BridgeReleaseEditForm) throws {
            read.set(form)
        }
        override func next() async throws -> BridgeArtistField? {
            try await read.next()
        }
        override func cancel() async throws { read.cancel() }
    }

    final class FakeReleaseEditTracksRead: ReleaseEditTracksSubscription,
        @unchecked Sendable
    {
        private let read: ReleaseEditPartRead<[BridgeTrackTableSide]?>

        init(line: OwedAnswers) {
            read = ReleaseEditPartRead(
                line: line,
                part: .tracks,
                answer: \.tracks
            )
            super.init(noHandle: ReleaseEditTracksSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editor read needs an answer queue.")
        }

        override func setForm(form: BridgeReleaseEditForm) throws {
            read.set(form)
        }
        override func next() async throws -> [BridgeTrackTableSide]? {
            try await read.next()
        }
        override func cancel() async throws { read.cancel() }
    }

    final class FakeReleaseEditFilesRead: ReleaseEditFilesSubscription,
        @unchecked Sendable
    {
        private let read: ReleaseEditPartRead<[BridgeMappingFileRow]?>

        init(line: OwedAnswers) {
            read = ReleaseEditPartRead(
                line: line,
                part: .files,
                answer: \.files
            )
            super.init(noHandle: ReleaseEditFilesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editor read needs an answer queue.")
        }

        override func setForm(form: BridgeReleaseEditForm) throws {
            read.set(form)
        }
        override func next() async throws -> [BridgeMappingFileRow]? {
            try await read.next()
        }
        override func cancel() async throws { read.cancel() }
    }

    final class FakeReleaseEditImagesRead: ReleaseEditImagesSubscription,
        @unchecked Sendable
    {
        private let read: ReleaseEditPartRead<[BridgeReleaseImage]?>

        init(line: OwedAnswers) {
            read = ReleaseEditPartRead(
                line: line,
                part: .images,
                answer: \.images
            )
            super.init(noHandle: ReleaseEditImagesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editor read needs an answer queue.")
        }

        override func setForm(form: BridgeReleaseEditForm) throws {
            read.set(form)
        }
        override func next() async throws -> [BridgeReleaseImage]? {
            try await read.next()
        }
        override func cancel() async throws { read.cancel() }
    }

    final class FakeReleaseEditFiledAlbumRead:
        ReleaseEditFiledAlbumSubscription, @unchecked Sendable
    {
        private let read: ReleaseEditPartRead<BridgeDraftAlbum?>

        init(line: OwedAnswers) {
            read = ReleaseEditPartRead(
                line: line,
                part: .filedAlbum,
                answer: \.filedAlbum
            )
            super.init(noHandle: ReleaseEditFiledAlbumSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editor read needs an answer queue.")
        }

        override func setForm(form: BridgeReleaseEditForm) throws {
            read.set(form)
        }
        override func next() async throws -> BridgeDraftAlbum? {
            try await read.next()
        }
        override func cancel() async throws { read.cancel() }
    }

    final class FakeReleaseEditFilesToReadRead:
        ReleaseEditFilesToReadSubscription, @unchecked Sendable
    {
        private let read: ReleaseEditPartRead<[String]?>

        init(line: OwedAnswers) {
            read = ReleaseEditPartRead(
                line: line,
                part: .filesToRead,
                answer: \.filesToRead
            )
            super.init(noHandle: ReleaseEditFilesToReadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("The fake editor read needs an answer queue.")
        }

        override func setForm(form: BridgeReleaseEditForm) throws {
            read.set(form)
        }
        override func next() async throws -> [String]? { try await read.next() }
        override func cancel() async throws { read.cancel() }
    }

#endif
