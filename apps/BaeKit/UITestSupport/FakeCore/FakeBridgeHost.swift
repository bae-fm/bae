#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// A `BridgeHost` with no core object behind it, for the tests of what the
    /// apps do over a host: opening, closing, creating, restoring and removing
    /// libraries. It answers its library listing from the state its test gives,
    /// and records each call it answers in the line's log. A test that needs
    /// another call subclasses it and overrides that call; a call nobody fakes
    /// stops with the handle-less precondition that names it. The restores, the
    /// joins and the resets are `FakeBootstrapHost`'s.
    ///
    /// The bridge's progress objects (an opening, a setup, a closing) are made
    /// from a real host, so the fake hands out handle-less ones of its own:
    /// `openProgress`, `setupSteps`, `closingSteps` and `bootstrap` make the
    /// steps the apps follow, over streams that carry nothing.
    open class FakeBridgeHost: FakeBootstrapHost, @unchecked Sendable {
        private let libraryState: Recorded<[BridgeLibrary]>
        /// What the codes a test types read as. Any other code reads as core
        /// reads it.
        public let codes = Recorded<[String: BridgeCodeInfo]>([:])
        /// What an open of a library by id fails with, when a test sets it.
        public let openError = Recorded<BridgeOpenError?>(nil)
        /// What each library the host opens has, as `wiring` says.
        let contents = Recorded(FakeLibraryContents())
        /// The handle of the library the host opened last.
        public let openedHandle = Recorded<FakeAppHandle?>(nil)
        /// What cancels the finishing of a reset or a restore that ran last.
        public let finishingCancellation = Recorded<FakeCancellation?>(nil)
        /// What a read of the libraries throws, when a test sets it.
        public let listLibrariesFailure = Recorded<BridgeError?>(nil)
        /// Whether the system refuses bae the local network.
        public let localNetworkRefused = Recorded<Bool>(false)
        /// What removals leave on this device.
        public let removals: FakeHostRemovals
        /// The restore codes saved in the keychain.
        public let savedCodes = Recorded<[BridgeSavedRestoreEntry]>([])
        /// The join or restore this device has under way.
        public let unfinished = FakeUnfinishedWork()

        /// A host that lists `libraries`.
        public init(
            line: OwedAnswers = OwedAnswers(),
            libraries: [BridgeLibrary] = []
        ) {
            removals = FakeHostRemovals(line: line)
            libraryState = Recorded(libraries)
            super.init(line: line)
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake host is made by init(line:libraries:)")
        }

        open override func listLibraries() async throws -> BridgeLibraryListing
        {
            try await line.cancellableRead("listLibraries") {
                if let failure = listLibrariesFailure.value { throw failure }
                return .stub(libraries)
            }
        }

        /// How a library stands with its storage, which the fake always
        /// answers as holding unsent changes.
        open override func libraryStanding(libraryId: String) async throws
            -> BridgeLibraryStanding
        {
            try await line.cancellableRead("libraryStanding", libraryId) {
                BridgeLibraryStanding(state: .unsentChanges, lastSynced: nil)
            }
        }

        // MARK: What the welcome lists

        /// The restore codes saved in the keychain, `savedCodes`.
        open override func savedRestoreCodes() async throws
            -> BridgeSavedRestoreListing
        {
            try await line.cancellableRead("savedRestoreCodes") {
                .preview(savedCodes.value)
            }
        }

        /// The deletion of a saved code, which leaves it out of `savedCodes`.
        open override func forgetSavedRestoreCode(libraryId: String)
            async throws
        {
            try await line.cancellableCall("forgetSavedRestoreCode", libraryId)
            {
                savedCodes.change { entries in
                    entries.removeAll { entry in
                        switch entry {
                        case .readable(let code):
                            code.info().libraryId == libraryId
                        case .unreadable(let id, _): id == libraryId
                        }
                    }
                }
            }
        }

        // MARK: Opening

        /// The start of the app: the removal an earlier run left unfinished,
        /// or the open of the first library listed.
        open override func startApp(
            restorePlayback: Bool,
            loading: BridgeLibraryLoading,
            cancellation: BridgeCancellation
        ) async throws -> BridgeStartup {
            try await started(
                HostedOpen(
                    restorePlayback: restorePlayback,
                    loading: loading,
                    cancellation: cancellation
                )
            )
        }

        /// The open of a library by id, its reset or restore finished first
        /// when the listing says it stopped partway. Finishing it answers as
        /// `bootstrapError` and `bootstrapResult` say.
        open override func openLibrary(
            libraryId: String,
            restorePlayback: Bool,
            loading: BridgeLibraryLoading,
            cancellation: BridgeCancellation
        ) async throws -> BridgeOpened {
            try await opened(
                libraryId,
                HostedOpen(
                    restorePlayback: restorePlayback,
                    loading: loading,
                    cancellation: cancellation
                )
            )
        }

        /// The finishing of a reset after signing in again, which answers as
        /// `answerSigningIn` does.
        open override func finishResetSignedIn(
            libraryId: String,
            restorePlayback: Bool,
            loading: BridgeLibraryLoading,
            cancellation: BridgeCancellation
        ) async throws -> BridgeOpened {
            try await finishedSigningIn(
                libraryId,
                HostedOpen(
                    restorePlayback: restorePlayback,
                    loading: loading,
                    cancellation: cancellation
                )
            )
        }

        /// The join this device has under way for a library, of which the
        /// fake has none.
        open override func unfinishedJoinFor(libraryId: String) async throws
            -> BridgeUnfinishedJoin?
        {
            try await line.cancellableRead(
                "unfinishedJoinFor",
                libraryId
            ) { nil }
        }

        /// The setup to go on with, `unfinished.setup`, unless an
        /// unfinished join can't be read.
        open override func unfinishedSetup(libraryId: String?) async throws
            -> BridgeUnfinishedSetup?
        {
            try await line.cancellableRead(
                "unfinishedSetup",
                libraryId ?? ""
            ) {
                try unfinished.foundSetup()
            }
        }

        /// The removal of the unfinished join that can't be read.
        open override func discardUnfinishedInstallation(libraryId: String)
            async throws
        {
            try await line.cancellableCall(
                "discardUnfinishedInstallation",
                libraryId
            ) {
                unfinished.unreadableInstallation.change { $0 = nil }
            }
        }

        // MARK: Removals

        /// What the person should know before removing the closed library,
        /// `removals.before`. The read ends as cancelled once the app cancels
        /// its task, as core's does.
        open override func beforeRemoval(
            libraryId: String,
            opening: BridgeLibraryOpening
        ) async throws -> BridgeBeforeRemoval {
            try await line.cancellableCall("beforeRemoval", libraryId) {
                removals.before.value
            }
        }

        // MARK: The local network

        /// The app came to the front.
        open override func cameToFront() { line.record("cameToFront") }

        /// Whether the system refuses bae the local network, as
        /// `localNetworkRefused` says when the app opens the read.
        open override func subscribeLocalNetworkRefused()
            -> LocalNetworkRefusedSubscription
        {
            let read = SilentLocalNetworkRefused(line: line)
            read.values.owe(localNetworkRefused.value)
            return read
        }

        /// The removal of a library that opens but isn't open, which leaves
        /// it out of the listing.
        open override func removeClosedLibrary(
            libraryId: String,
            opening: BridgeLibraryOpening,
            closing: BridgeLibraryClosing
        ) async throws -> BridgeLibraryRemoval {
            try await removals.removeClosed(
                libraryId,
                opening: opening,
                closing: closing
            ) {
                leave(libraryId)
            }
        }

        /// The removal of a library that can't open, which leaves it out of
        /// the listing.
        open override func removeUnopenableLibrary(
            libraryId: String,
            closing: BridgeLibraryClosing?
        ) async throws -> BridgeLibraryRemoval {
            try await removals.removeUnopenable(libraryId, closing: closing) {
                leave(libraryId)
            }
        }

        /// The end of a removal that stopped partway, which leaves the library
        /// out of the listing.
        open override func finishDeletion(
            libraryId: String,
            closing: BridgeLibraryClosing?
        ) async throws -> BridgeLibraryRemoval {
            try await removals.finishDeletion(libraryId) { leave(libraryId) }
        }

        open override func finishRemovals(setup: BridgeLibrarySetup)
            async throws -> BridgeLibraryRemoval
        {
            try await removals.finish(setup)
        }
    }

    extension FakeBridgeHost {
        /// The libraries the host lists.
        public var libraries: [BridgeLibrary] {
            get { libraryState.value }
            set { libraryState.change { $0 = newValue } }
        }

        /// Leaves `libraryId` out of the listing, as a removal does.
        public func leave(_ libraryId: String) {
            libraries.removeAll { $0.id == libraryId }
        }

        // MARK: Progress objects

        /// What a start of the app or an open of a library is followed
        /// through, which the host's calls write their work into.
        @MainActor
        public func loading(
            bugReporter: BugReports = BugReports(RecordingBugReporter())
        ) -> LibraryLoading {
            LibraryLoading(
                loading: FakeLibraryLoading(line: line, followed: followed),
                cancellation: FakeCancellation(),
                bugReporter: bugReporter
            )
        }

        /// The steps of an open, which no call writes into.
        public func openProgress(
            bugReporter: BugReports = BugReports(RecordingBugReporter())
        ) -> LibraryOpenProgress {
            LibraryOpenProgress(
                opening: FakeLibraryOpening(line: line),
                bugReporter: bugReporter
            )
        }

        /// The steps of a close, which no call writes into.
        public func closingSteps(
            bugReporter: BugReports = BugReports(RecordingBugReporter())
        ) -> LibraryClosingSteps {
            LibraryClosingSteps(
                closing: FakeLibraryClosing(line: line),
                bugReporter: bugReporter
            )
        }

        /// The wiring of the apps over this host: its fake steps, and for each
        /// library it opens a `FakeAppHandle` whose albums are
        /// `albums(libraryId)`, whose people are `members(libraryId)`, whose
        /// transfers and storage are `transfers(libraryId)` and whose removal
        /// leaves the library out of the listing.
        public func wiring(
            albums: @escaping @Sendable (String) -> [FakeAlbumPage] = { _ in []
            },
            members: @escaping @Sendable (String) -> BridgeMembersView? = { _ in
                nil
            },
            transfers: @escaping @Sendable (String) -> FakeTransfers.Fixture = {
                _ in .init()
            }
        ) -> HostWiring {
            contents.change {
                $0 = FakeLibraryContents(
                    albums: albums,
                    members: members,
                    transfers: transfers
                )
            }
            return HostWiring(
                loading: { [self] in loading() },
                openProgress: { [self] in openProgress() },
                closingSteps: { [self] in closingSteps() },
                setupSteps: { [self] in setupSteps() },
                resetSteps: { [self] in resetSteps() },
                unanswered: line.unanswered
            )
        }

        /// The steps of a setup call, which no call writes into.
        public func setupSteps(
            bugReporter: BugReports = BugReports(RecordingBugReporter())
        ) -> LibrarySetupSteps {
            LibrarySetupSteps(
                setup: FakeLibrarySetup(line: line),
                bugReporter: bugReporter
            )
        }

        /// The steps of a device reset, which no call writes into.
        @MainActor
        public func resetSteps() -> DeviceResetSteps {
            DeviceResetSteps(
                setup: FakeLibrarySetup(line: line, followed: followed),
                bugReporter: BugReports(RecordingBugReporter()),
                cancellation: FakeCancellation()
            )
        }

        /// The welcome's library setup over this host: it reads `codes`, and
        /// runs each restore and join as `bootstrap` does.
        public func librarySetup(
            deviceName: String,
            wiring: HostWiring,
            bugReporter: BugReports
        ) -> LibrarySetup {
            LibrarySetup.live(
                host: self,
                deviceName: deviceName,
                bugReporter: bugReporter,
                wiring: wiring,
                decodeCode: { [codes] code in
                    try codes.value[code] ?? decodeCodeInfo(code: code)
                },
                makeBootstrap: {
                    self.bootstrap(
                        deviceName: deviceName,
                        bugReporter: bugReporter
                    )
                }
            )
        }

        /// A restore or join attempt over this host, whose setups and openings
        /// are the fake's.
        @MainActor
        public func bootstrap(
            deviceName: String,
            bugReporter: BugReports = BugReports(RecordingBugReporter())
        ) -> LibraryBootstrap {
            let line = line
            return LibraryBootstrap(
                host: self,
                deviceName: deviceName,
                bugReporter: bugReporter,
                makeSetup: { [bootstrapStates, followed] in
                    FakeLibrarySetup(
                        line: line,
                        states: bootstrapStates.value,
                        followed: followed
                    )
                },
                makeOpening: { FakeLibraryOpening(line: line) }
            )
        }
    }

    /// An opening whose steps stream carries nothing.
    final class FakeLibraryOpening: BridgeLibraryOpening, @unchecked Sendable {
        private let line: OwedAnswers

        init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeLibraryOpening.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake opening is made by init(line:)")
        }

        override func feedOpenSteps() -> FastValueStream {
            FakeFastValueStream(line: line)
        }
    }

    /// The states read and the steps stream that the app made last of a
    /// setup, where a test moves a restore, join, pairing or reset on.
    final class FollowedSetup: Sendable {
        let states = Recorded<PullQueue<BridgeBootstrapState>?>(nil)
        let steps = Recorded<FakeFastValueStream?>(nil)
    }

    /// A setup whose steps stream carries the steps a test gives it, and
    /// whose states are those its test gives.
    final class FakeLibrarySetup: BridgeLibrarySetup, @unchecked Sendable {
        private let line: OwedAnswers
        private let states: [BridgeBootstrapState]
        private let followed: FollowedSetup?
        /// The steps stream the app made last of this setup.
        let steps = Recorded<FakeFastValueStream?>(nil)

        init(
            line: OwedAnswers,
            states: [BridgeBootstrapState] = [],
            followed: FollowedSetup? = nil
        ) {
            self.line = line
            self.states = states
            self.followed = followed
            super.init(noHandle: BridgeLibrarySetup.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake setup is made by init(line:)")
        }

        override func feedSetupSteps() -> FastValueStream {
            let stream = FakeFastValueStream(line: line)
            steps.change { $0 = stream }
            followed?.steps.change { $0 = stream }
            return stream
        }

        override func subscribeStates() -> SetupStatesSubscription {
            let subscription = FakeSetupStates(line: line, states: states)
            followed?.states.change { $0 = subscription.values }
            return subscription
        }
    }

    /// A closing whose steps stream carries the steps a test gives it.
    public final class FakeLibraryClosing: BridgeLibraryClosing,
        @unchecked Sendable
    {
        public let steps: FakeFastValueStream

        init(line: OwedAnswers) {
            steps = FakeFastValueStream(line: line)
            super.init(noHandle: BridgeLibraryClosing.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake closing is made by init(line:)")
        }

        public override func feedClosingSteps() -> FastValueStream { steps }
    }

    /// The states of a setup: each the test gives, then each the test moves
    /// it to (`moveBootstrap`); a pull after those waits until the caller
    /// cancels it.
    final class FakeSetupStates: SetupStatesSubscription, @unchecked Sendable {
        let values: PullQueue<BridgeBootstrapState>

        init(line: OwedAnswers, states: [BridgeBootstrapState]) {
            values = PullQueue(
                line: line,
                name: "SetupStatesSubscription",
                arguments: .nothing,
                owesFirstAnswer: false
            )
            for state in states { values.owe(state) }
            super.init(noHandle: SetupStatesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:states:)")
        }

        override func next() async throws -> BridgeBootstrapState {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
