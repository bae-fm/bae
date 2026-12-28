#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What core answers the desktop Storage Manager: the releases its list
    /// shows, what its inspector shows for each release and what its upload
    /// queue holds. Its export queue holds no file.
    public struct FakeStorageFixture: Sendable {
        let rows: [BridgeStorageRow]
        /// The upload queue's value; `nil` while the queue holds no file.
        public var uploadQueue: BridgeUploadQueueRun?

        #if os(macOS)
            /// The inspector's value for a release, by release id.
            let inspectors: [String: BridgeStorageInspector]
            /// The details of a file, by file id; the file details know no
            /// other file.
            let files: [String: BridgeFile]

            public init(
                rows: [BridgeStorageRow] = [],
                inspectors: [String: BridgeStorageInspector] = [:],
                files: [String: BridgeFile] = [:]
            ) {
                self.rows = rows
                self.inspectors = inspectors
                self.files = files
            }
        #else
            public init(rows: [BridgeStorageRow] = []) {
                self.rows = rows
            }
        #endif
    }

    /// The desktop Storage Manager's reads over a fixture, whose inspector
    /// values a test can change (`deliverInspector`).
    public final class FakeStorageManager: Sendable {
        private let line: OwedAnswers
        private let fixture: FakeStorageFixture
        private let uploadQueueReads = CallLog<FakeStorageUploadQueueRead>()
        /// The list of releases, its count and its selection.
        public let list: FakeStorageList
        /// The upload queue's value now.
        private let currentUploadQueue: Recorded<BridgeUploadQueueRun?>
        private let downloadQueueReads = CallLog<FakeStorageDownloadQueueRead>()
        /// The download queue's value now.
        private let currentDownloadQueue = Recorded<BridgeReleaseQueueRun?>(
            nil
        )
        #if os(macOS)
            private let inspectorReads = CallLog<FakeStorageInspectorRead>()
            /// The inspector values that have changed since the fixture; `nil`
            /// for a release the library no longer holds.
            private let changedInspectors =
                Recorded<[String: BridgeStorageInspector?]>([:])
            /// The reads that fail, by release id and by file id.
            private let inspectorFailures = Recorded<[String: BridgeError]>([:])
            private let fileFailures = Recorded<[String: BridgeError]>([:])
        #endif

        init(line: OwedAnswers, fixture: FakeStorageFixture) {
            self.line = line
            self.fixture = fixture
            list = FakeStorageList(line: line, rows: fixture.rows)
            currentUploadQueue = Recorded(fixture.uploadQueue)
        }

        // MARK: The queues

        func uploadQueue() -> FakeStorageUploadQueueRead {
            let read = FakeStorageUploadQueueRead(
                line: line,
                value: currentUploadQueue.value
            )
            uploadQueueReads.record(read)
            return read
        }

        #if os(macOS)
            /// Core's upload queue changes to `queue`.
            public func deliverUploadQueue(_ queue: BridgeUploadQueueRun?) {
                currentUploadQueue.change { $0 = queue }
                for read in uploadQueueReads.all { read.changed(to: queue) }
            }
        #endif

        func downloadQueue() -> FakeStorageDownloadQueueRead {
            let read = FakeStorageDownloadQueueRead(
                line: line,
                value: currentDownloadQueue.value
            )
            downloadQueueReads.record(read)
            return read
        }

        #if os(macOS)
            /// Core's download queue changes to `queue`.
            public func deliverDownloadQueue(_ queue: BridgeReleaseQueueRun?) {
                currentDownloadQueue.change { $0 = queue }
                for read in downloadQueueReads.all { read.changed(to: queue) }
            }
        #endif

        func outputQueue() -> FakeStorageOutputQueueRead {
            FakeStorageOutputQueueRead(line: line)
        }

        // MARK: The inspector

        #if os(macOS)
            func inspector() -> FakeStorageInspectorRead {
                let read = FakeStorageInspectorRead(line: line) { request in
                    // The release is the one the list's selection answer
                    // names as its sole one.
                    let selection = self.list.answer(
                        for: request.selected,
                        request.filter,
                        request.search
                    )
                    guard let id = selection.held?.sole?.releaseId else {
                        return nil
                    }
                    if let failure = self.inspectorFailures.value[id] {
                        throw failure
                    }
                    if let changed = self.changedInspectors.value[id] {
                        return changed
                    }
                    return self.fixture.inspectors[id]
                }
                inspectorReads.record(read)
                list.follow { read.listChanged() }
                return read
            }

            /// Core's inspector of the release `id` names changes to
            /// `inspector`; `nil` once the library no longer holds it.
            public func deliverInspector(
                _ inspector: BridgeStorageInspector?,
                of id: String
            ) {
                changedInspectors.change {
                    $0.updateValue(inspector, forKey: id)
                }
                for read in inspectorReads.all { read.changed(releaseId: id) }
            }

            /// Core fails to read the release `id` names with `error`, or
            /// reads it again once `error` is `nil`.
            public func failInspector(of id: String, with error: BridgeError?) {
                inspectorFailures.change { $0[id] = error }
            }

            /// Core fails to read the file `id` names with `error`, or reads
            /// it again once `error` is `nil`.
            public func failFile(_ id: String, with error: BridgeError?) {
                fileFailures.change { $0[id] = error }
            }

            func file() -> FakeStorageFileRead {
                FakeStorageFileRead(line: line) { id in
                    if let failure = self.fileFailures.value[id] {
                        throw failure
                    }
                    return self.fixture.files[id]
                }
            }
        #endif
    }

    final class FakeStorageUploadQueueRead: StorageUploadQueueSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeUploadQueueRun?>

        /// Answers `value`, the queue while it holds a file, and then each
        /// value the queue changes to.
        init(line: OwedAnswers, value: BridgeUploadQueueRun?) {
            values = PullQueue(
                line: line,
                name: "StorageUploadQueueSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: StorageUploadQueueSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        func changed(to value: BridgeUploadQueueRun?) {
            values.owe(value)
        }

        override func next() async throws -> BridgeUploadQueueRun? {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    final class FakeStorageDownloadQueueRead: StorageDownloadQueueSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeReleaseQueueRun?>

        /// Answers `value`, the queue while it holds a file, and then each
        /// value the queue changes to.
        init(line: OwedAnswers, value: BridgeReleaseQueueRun?) {
            values = PullQueue(
                line: line,
                name: "StorageDownloadQueueSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: StorageDownloadQueueSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:value:)")
        }

        func changed(to value: BridgeReleaseQueueRun?) {
            values.owe(value)
        }

        override func next() async throws -> BridgeReleaseQueueRun? {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    final class FakeStorageOutputQueueRead: StorageOutputQueueSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeReleaseQueueRun?>

        /// Answers that the queue holds no file.
        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "StorageOutputQueueSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe(nil)
            super.init(noHandle: StorageOutputQueueSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        override func next() async throws -> BridgeReleaseQueueRun? {
            try await values.next()
        }

        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    #if os(macOS)
        /// The inspector's read: nothing until `setId` names a request, then
        /// what `answer` gives that request.
        final class FakeStorageInspectorRead: StorageInspectorSubscription,
            @unchecked Sendable
        {
            private let read:
                SelectedRead<
                    BridgeStorageInspectorRequest,
                    BridgeStorageInspectorSnapshot
                >

            init(
                line: OwedAnswers,
                answer:
                    @escaping @Sendable (BridgeStorageInspectorRequest) throws
                    -> BridgeStorageInspector?
            ) {
                read = SelectedRead(
                    line: line,
                    name: "StorageInspectorSubscription",
                    setIdCall: "storageInspector.setId",
                    awaitsFirstAnswer: true,
                    describeId: Self.describe
                ) { request in
                    BridgeStorageInspectorSnapshot(
                        id: request,
                        value: try answer(request)
                    )
                }
                super.init(noHandle: StorageInspectorSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(line:answer:)")
            }

            /// The selected ids of `request`, followed by its filter and
            /// search text where they narrow the list.
            private static func describe(
                _ request: BridgeStorageInspectorRequest
            ) -> String {
                var words = [request.selected.joined(separator: ", ")]
                if request.filter != .all { words.append("\(request.filter)") }
                if !request.search.isEmpty { words.append(request.search) }
                return words.joined(separator: " ")
            }

            override func setId(id: BridgeStorageInspectorRequest) throws {
                read.setId(id)
            }

            /// The release `releaseId` names changed: a read that asks about
            /// it answers again.
            func changed(releaseId: String) {
                read.changed { $0.selected.contains(releaseId) }
            }

            /// The list's releases changed: the read answers for the request
            /// it was last set to.
            func listChanged() { read.changed { _ in true } }

            override func next() async throws -> BridgeStorageInspectorSnapshot
            {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }

        /// The file details' read of one file, which `answer` answers.
        final class FakeStorageFileRead: StorageFileSubscription,
            @unchecked Sendable
        {
            private let read: SelectedRead<String, BridgeStorageFileSnapshot>

            init(
                line: OwedAnswers,
                answer: @escaping @Sendable (String) throws -> BridgeFile?
            ) {
                read = SelectedRead(
                    line: line,
                    name: "StorageFileSubscription",
                    setIdCall: "storageFile.setId",
                    awaitsFirstAnswer: true
                ) { id in
                    BridgeStorageFileSnapshot(id: id, value: try answer(id))
                }
                super.init(noHandle: StorageFileSubscription.NoHandle())
            }

            required init(unsafeFromHandle handle: UInt64) {
                preconditionFailure("a fake read is made by init(line:)")
            }

            override func setId(id: String) throws { read.setId(id) }

            override func next() async throws -> BridgeStorageFileSnapshot {
                try await read.next()
            }

            override func cancel() async throws { try await read.cancel() }
        }
    #endif
#endif
