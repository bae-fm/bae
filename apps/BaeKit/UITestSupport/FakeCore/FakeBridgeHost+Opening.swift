#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore

    /// What the libraries a `FakeBridgeHost` opens have, by library id.
    struct FakeLibraryContents: Sendable {
        var albums: @Sendable (String) -> [FakeAlbumPage] = { _ in [] }
        var members: @Sendable (String) -> BridgeMembersView? = { _ in nil }
        var transfers: @Sendable (String) -> FakeTransfers.Fixture = { _ in
            .init()
        }
    }

    /// What the app hands a call that opens a library.
    struct HostedOpen: Sendable {
        let restorePlayback: Bool
        let loading: BridgeLibraryLoading
        let cancellation: BridgeCancellation
    }

    extension FakeBridgeHost {
        /// What the start of the app does once it found the libraries.
        private enum Found {
            case answer(BridgeStartupAnswer)
            case library(String)
        }

        func started(_ open: HostedOpen) async throws -> BridgeStartup {
            say(.findingLibraries, to: open)
            let (found, notRemoved) = try await line.cancellableRead(
                "startApp"
            ) { [self] in
                (find(), removals.takeNotRemoved())
            }
            let answer: BridgeStartupAnswer
            switch found {
            case .answer(let found): answer = found
            case .library(let libraryId):
                do {
                    answer = .opened(
                        libraryId: libraryId,
                        opened: try await opened(libraryId, open)
                    )
                }
                catch let error as BridgeOpenError {
                    answer = .notOpened(libraryId: libraryId, error: error)
                }
            }
            return BridgeStartup(answer: answer, notRemoved: notRemoved)
        }

        private func find() -> Found {
            if let removal = removals.left.value, removal.filesRemain {
                return .answer(.removalUnfinished(removal: removal))
            }
            if let failure = listLibrariesFailure.value {
                return .answer(.librariesNotFound(error: failure))
            }
            guard let first = libraries.first else {
                return .answer(.noLibrary)
            }
            if case .unreadable(let error) = first.state {
                return .answer(.unreadable(libraryId: first.id, error: error))
            }
            return .library(first.id)
        }

        /// What an open by id came to.
        private enum OpenedById {
            case library(AppHandle)
            case finishesReset(from: BridgeStoredAt)
            case finishesRestore
        }

        func opened(_ libraryId: String, _ open: HostedOpen) async throws
            -> BridgeOpened
        {
            say(.opening, to: open)
            let opened: OpenedById = try await line.cancellableRead(
                "openLibrary",
                "\(libraryId), \(open.restorePlayback)"
            ) { [self] in
                if let error = openError.value { throw error }
                switch libraries.first(where: { $0.id == libraryId })?.state {
                case .resetUnfinished(let from, _):
                    return .finishesReset(from: from)
                case .restoreUnfinished: return .finishesRestore
                default: return .library(handle(of: libraryId))
                }
            }
            switch opened {
            case .library(let library):
                return BridgeOpened(library: library, warning: nil)
            case .finishesReset(let from):
                return try await finished(
                    libraryId,
                    open,
                    work: .finishingReset(from: from),
                    stopped: { .ResetUnfinished(from: from, error: $0) },
                    answer: { [self] in
                        try await answerBootstrap(
                            "finishReset",
                            libraryId,
                            isCommand: false
                        )
                    }
                )
            case .finishesRestore:
                return try await finished(
                    libraryId,
                    open,
                    work: .finishingRestore(libraryId: libraryId),
                    stopped: { .RestoreUnfinished(error: $0) },
                    answer: { [self] in
                        try await answerCancellably(
                            "finishRestore",
                            libraryId,
                            cancellation: open.cancellation,
                            isCommand: false
                        )
                    }
                )
            }
        }

        func finishedSigningIn(_ libraryId: String, _ open: HostedOpen)
            async throws -> BridgeOpened
        {
            let from = resetSource(of: libraryId)
            return try await finished(
                libraryId,
                open,
                work: .finishingReset(from: from),
                stopped: { .ResetUnfinished(from: from, error: $0) },
                answer: { [self] in
                    try await answerSigningIn(
                        "finishResetSignedIn",
                        libraryId,
                        cancellation: open.cancellation,
                        isCommand: false
                    )
                }
            )
        }

        /// Where the listing says the stopped reset of `libraryId` loads the
        /// library from, or `openError` does.
        private func resetSource(of libraryId: String) -> BridgeStoredAt {
            if case .ResetUnfinished(let from, _) = openError.value {
                return from
            }
            if case .resetUnfinished(let from, _) =
                libraries.first(where: { $0.id == libraryId })?.state
            {
                return from
            }
            return .cloud
        }

        /// The finishing that `answer` runs, and then the open of the library
        /// it put in place; a failure answers as `stopped` says. `answer`
        /// calls no command: the finishing is part of the open.
        private func finished(
            _ libraryId: String,
            _ open: HostedOpen,
            work: BridgeStartWork,
            stopped: (BridgeError) -> BridgeOpenError,
            answer: () async throws -> BridgeBootstrapResult
        ) async throws -> BridgeOpened {
            finishingCancellation.change {
                $0 = open.cancellation as? FakeCancellation
            }
            say(work, to: open)
            let result: BridgeBootstrapResult
            do {
                result = try await answer()
            }
            catch let error as BridgeError {
                throw stopped(error)
            }
            say(.opening, to: open)
            switch result {
            case .opened(let library):
                return BridgeOpened(
                    library: try library.open(
                        restorePlayback: open.restorePlayback
                    ),
                    warning: nil
                )
            case .published(let library, let warning):
                return BridgeOpened(
                    library: try library.open(
                        restorePlayback: open.restorePlayback
                    ),
                    warning: warning
                )
            case .savedCodeRemoved, .declined, .joinRequestSent, .callUnderWay:
                throw line.fail(
                    "Finishing \(libraryId) answered what opens no library"
                )
            }
        }

        /// The app follows that `open`'s call now runs `work`.
        private func say(_ work: BridgeStartWork, to open: HostedOpen) {
            guard let loading = open.loading as? FakeLibraryLoading else {
                line.fail("A call got a loading the fake can't write")
                return
            }
            loading.work.owe(work)
        }

        /// The handle of the library `libraryId`, whose removal leaves it out
        /// of the listing.
        func handle(of libraryId: String) -> FakeAppHandle {
            let contents = contents.value
            let pages = contents.albums(libraryId)
            let handle = FakeAppHandle(
                line: line,
                albumRows: pages.map(\.appearance),
                albumPages: pages,
                members: contents.members(libraryId),
                transfers: contents.transfers(libraryId),
                libraryId: libraryId,
                removed: { [self] in leave(libraryId) }
            )
            handle.removal.leaves.change { $0 = removals.leaves.value }
            openedHandle.change { $0 = handle }
            return handle
        }
    }

    /// What a fake start or open is followed through: the work its call says,
    /// and a setup whose states and steps a test gives.
    final class FakeLibraryLoading: BridgeLibraryLoading, @unchecked Sendable {
        let work: PullQueue<BridgeStartWork>
        private let line: OwedAnswers
        private let followed: FollowedSetup

        init(line: OwedAnswers, followed: FollowedSetup) {
            self.line = line
            self.followed = followed
            work = PullQueue(
                line: line,
                name: "StartWorkSubscription",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            super.init(noHandle: BridgeLibraryLoading.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake loading is made by init(line:followed:)"
            )
        }

        override func subscribeWork() -> StartWorkSubscription {
            FakeStartWork(work)
        }

        override func opening() -> BridgeLibraryOpening {
            FakeLibraryOpening(line: line)
        }

        override func setup() -> BridgeLibrarySetup {
            FakeLibrarySetup(line: line, followed: followed)
        }
    }

    /// The work a fake start or open says, one after another.
    private final class FakeStartWork: StartWorkSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeStartWork>

        init(_ values: PullQueue<BridgeStartWork>) {
            self.values = values
            super.init(noHandle: StartWorkSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(_:)")
        }

        override func next() async throws -> BridgeStartWork {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
