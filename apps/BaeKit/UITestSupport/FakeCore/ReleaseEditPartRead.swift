#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore

    private final class ReleaseEditPartRead<Value: Sendable>: Sendable {
        private let line: OwedAnswers
        private let part: FakeReleaseEditSnapshot.Part
        private let answer: KeyPath<FakeReleaseEditSnapshot, Value> & Sendable
        private let values: PullQueue<Value>
        private let changedSinceOpening = Recorded<Bool?>(nil)
        /// What the wait for the screen to take the part of the form set last
        /// fails with.
        private let deliveryFailure = Recorded<BridgeError?>(nil)

        init(
            line: OwedAnswers,
            part: FakeReleaseEditSnapshot.Part,
            answer: KeyPath<FakeReleaseEditSnapshot, Value> & Sendable
        ) {
            self.line = line
            self.part = part
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "releaseEdit.\(part)",
                arguments: .nothing,
                owesFirstAnswer: true
            )
        }

        func set(_ form: BridgeReleaseEditForm) throws {
            guard let form = form as? FakeReleaseEditForm else {
                throw line.fail(
                    "The fake editor’s \(part) read needs a fake form."
                )
            }
            line.record("releaseEdit.\(part).setForm", form.releaseId())
            if let failure = form.snapshot.readFailure { throw failure }
            deliveryFailure.change { $0 = form.snapshot.deliveryFailures[part] }
            changedSinceOpening.change { changed in
                let partChanged = form.snapshot.changedParts.contains(part)
                if changed == nil || partChanged
                    || (form.isOpening && changed == true)
                {
                    values.owe(form.snapshot[keyPath: answer])
                }
                changed = !form.isOpening && (partChanged || changed == true)
            }
        }

        func next() async throws -> Value { try await values.next() }
        func formDelivered() async throws {
            try await values.callOnceCaughtUp(
                "releaseEdit.\(part).formDelivered"
            ) {
                if let failure = deliveryFailure.value { throw failure }
            }
        }
        func cancel() async throws { try await values.cancelWhenHandedOn() }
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
            try read.set(form)
        }
        override func next() async throws -> BridgeReleaseEditHead? {
            try await read.next()
        }
        override func cancel() async throws { try await read.cancel() }
        override func formDelivered() async throws {
            try await read.formDelivered()
        }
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
            try read.set(form)
        }
        override func next() async throws -> BridgeArtistField? {
            try await read.next()
        }
        override func cancel() async throws { try await read.cancel() }
        override func formDelivered() async throws {
            try await read.formDelivered()
        }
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
            try read.set(form)
        }
        override func next() async throws -> [BridgeTrackTableSide]? {
            try await read.next()
        }
        override func cancel() async throws { try await read.cancel() }
        override func formDelivered() async throws {
            try await read.formDelivered()
        }
        func publish(_ tracks: [BridgeTrackTableSide]?) { read.publish(tracks) }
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
            try read.set(form)
        }
        override func next() async throws -> [BridgeMappingFileRow]? {
            try await read.next()
        }
        override func cancel() async throws { try await read.cancel() }
        override func formDelivered() async throws {
            try await read.formDelivered()
        }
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
            try read.set(form)
        }
        override func next() async throws -> [BridgeReleaseImage]? {
            try await read.next()
        }
        override func cancel() async throws { try await read.cancel() }
        override func formDelivered() async throws {
            try await read.formDelivered()
        }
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
            try read.set(form)
        }
        override func next() async throws -> BridgeDraftAlbum? {
            try await read.next()
        }
        override func cancel() async throws { try await read.cancel() }
        override func formDelivered() async throws {
            try await read.formDelivered()
        }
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
            try read.set(form)
        }
        override func next() async throws -> [String]? { try await read.next() }
        override func cancel() async throws { try await read.cancel() }
        override func formDelivered() async throws {
            try await read.formDelivered()
        }
    }

#endif
