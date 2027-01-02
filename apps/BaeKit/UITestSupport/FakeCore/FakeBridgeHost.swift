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
    /// stops with the handle-less precondition that names it.
    ///
    /// The bridge's progress objects (an opening, a setup, a closing) are made
    /// from a real host, so the fake hands out handle-less ones of its own:
    /// `openProgress`, `setupSteps`, `closingSteps` and `bootstrap` make the
    /// steps the apps follow, over streams that carry nothing.
    open class FakeBridgeHost: BridgeHost, @unchecked Sendable {
        /// The answers this host owes, which the test hands on one at a time.
        public let line: OwedAnswers
        private let libraryState: Recorded<[BridgeLibrary]>
        /// What the codes a test types read as. Any other code reads as core
        /// reads it.
        public let codes = Recorded<[String: BridgeCodeInfo]>([:])
        /// What a restore, a join, a pairing and a reset answer once the test
        /// hands their call on.
        public let bootstrapResult = Recorded<BridgeBootstrapResult?>(nil)
        /// What each of those calls fails with in place of `bootstrapResult`,
        /// when a test sets it.
        public let bootstrapError = Recorded<BridgeError?>(nil)
        /// Where each restore, join and pairing says it stands, in order.
        public let bootstrapStates = Recorded<[BridgeBootstrapState]>([])
        /// What the app follows of the restore, join, pairing or reset it set
        /// up last.
        let followed = FollowedSetup()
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
            self.line = line
            removals = FakeHostRemovals(line: line)
            libraryState = Recorded(libraries)
            super.init(noHandle: BridgeHost.NoHandle())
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

        /// The reset of a library on this device, which answers as
        /// `bootstrapError` and `bootstrapResult` say.
        open override func resetDevice(
            libraryId: String,
            deviceName: String,
            setup: BridgeLibrarySetup
        ) async throws -> BridgePreparedLibrary {
            try prepared(
                by: try await answerBootstrap("resetDevice", libraryId)
            )
        }

        /// The reset that signs in first, which answers as `answerSigningIn`
        /// does.
        open override func resetDeviceSignedIn(
            libraryId: String,
            deviceName: String,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation
        ) async throws -> BridgePreparedLibrary {
            try prepared(
                by: try await answerSigningIn(
                    "resetDeviceSignedIn",
                    libraryId,
                    cancellation: cancellation
                )
            )
        }

        /// The library that `result`, which a reset was told to answer, has.
        private func prepared(
            by result: BridgeBootstrapResult
        ) throws -> BridgePreparedLibrary {
            switch result {
            case .opened(let library):
                return BridgePreparedLibrary(library: library, warning: nil)
            case .published(let library, let warning):
                return BridgePreparedLibrary(
                    library: library,
                    warning: warning
                )
            case .savedCodeRemoved, .declined, .underWay:
                throw line.fail("A reset answered what opens no library")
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

        // MARK: Restoring and joining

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

        open override func restoreFromCode(
            code: String,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap(
                "restoreFromCode",
                "\(code), \(credentials?.accessKeyId ?? "no key")"
            )
        }

        /// A restore over this device's copy of a library, with the person's
        /// current restore code.
        open override func restoreReplacingDevice(
            libraryId: String,
            code: String,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            opening: BridgeLibraryOpening,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap(
                "restoreReplacingDevice",
                "\(libraryId), \(code), \(credentials?.accessKeyId ?? "no key")"
            )
        }

        open override func restoreFromSavedCode(
            saved: BridgeSavedRestoreCode,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap(
                "restoreFromSavedCode",
                saved.info().libraryId
            )
        }

        open override func joinWithInvite(
            code: String,
            name: String,
            deviceName: String,
            setup: BridgeLibrarySetup,
            control: BridgeJoinControl
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap("joinWithInvite", "\(code), \(name)")
        }

        open override func joinWithPairing(
            code: String,
            credentials: BridgeS3Credentials?,
            deviceName: String,
            setup: BridgeLibrarySetup,
            control: BridgeJoinControl
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap("joinWithPairing", code)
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

        open override func resumeJoin(
            join: BridgeUnfinishedJoin,
            setup: BridgeLibrarySetup,
            control: BridgeJoinControl
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap("resumeJoin", join.info().libraryName)
        }

        open override func resumeRestore(
            restore: BridgeUnfinishedRestore,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap(
                "resumeRestore",
                restore.info().libraryId
            )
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

        // MARK: Answering a restore, a join and a reset

        /// A reset that signs in first: it says that it is signing in, then
        /// answers as `answerBootstrap` does, unless the app cancels the
        /// sign-in, which ends it as cancelled, as core's call ends. The app
        /// passes its `DeviceResetSteps`' cancellation, which the fake makes
        /// as a `FakeCancellation`; another kind fails the test.
        func answerSigningIn(
            _ name: String,
            _ libraryId: String,
            cancellation: BridgeCancellation,
            isCommand: Bool = true
        ) async throws -> BridgeBootstrapResult {
            moveBootstrap(
                to: BridgeBootstrapState(
                    status: .signingIn(provider: .dropbox),
                    cancellable: true
                )
            )
            return try await answerCancellably(
                name,
                libraryId,
                cancellation: cancellation,
                isCommand: isCommand
            )
        }

        /// Answers as `answerBootstrap` does, unless the app cancels through
        /// `cancellation`, which ends the call as cancelled.
        func answerCancellably(
            _ name: String,
            _ libraryId: String,
            cancellation: BridgeCancellation,
            isCommand: Bool = true
        ) async throws -> BridgeBootstrapResult {
            guard let cancellation = cancellation as? FakeCancellation else {
                throw line.fail(
                    "\(name) got a cancellation the fake can't watch"
                )
            }
            return try await withThrowingTaskGroup(
                of: BridgeBootstrapResult.self
            ) { group in
                group.addTask {
                    try await self.answerBootstrap(
                        name,
                        libraryId,
                        isCommand: isCommand
                    )
                }
                group.addTask {
                    await cancellation.cancelled()
                    throw BridgeError.Cancelled
                }
                defer { group.cancelAll() }
                guard let answer = try await group.next() else {
                    preconditionFailure("the group has two tasks")
                }
                return answer
            }
        }

        /// The error `bootstrapError` holds, thrown, or else the answer
        /// `bootstrapResult` gives. The call ends as cancelled once the app
        /// cancels its task, as core's call does. A join also takes a cancel
        /// through its `BridgeJoinControl`, which the fake does not read.
        func answerBootstrap(
            _ name: String,
            _ arguments: String,
            isCommand: Bool = true
        ) async throws -> BridgeBootstrapResult {
            try await line.cancellableCall(
                name,
                arguments,
                isCommand: isCommand
            ) {
                [line, bootstrapError, bootstrapResult] in
                if let error = bootstrapError.value { throw error }
                guard let result = bootstrapResult.value else {
                    throw line.fail("The test gave no answer for \(name)")
                }
                return result
            }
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

        /// The running restore, join, pairing or reset now says it stands at
        /// `state`, once the test hands the answer on.
        public func moveBootstrap(to state: BridgeBootstrapState) {
            guard let states = followed.states.value else {
                line.fail(
                    "No restore, join, pairing or reset follows its state"
                )
                return
            }
            states.owe(state)
        }

        /// The running restore, join, pairing or reset now runs `step`, once
        /// the test hands the answer on.
        public func showBootstrapStep(_ step: BridgeBootstrapStep) {
            guard let steps = followed.steps.value else {
                line.fail(
                    "No restore, join, pairing or reset follows its steps"
                )
                return
            }
            steps.owe([
                BridgeFastValueChange(
                    key: Data(),
                    value: .bootstrapStep(step: step)
                )
            ])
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
