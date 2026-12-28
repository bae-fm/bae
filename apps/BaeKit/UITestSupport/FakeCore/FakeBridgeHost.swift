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
        /// What preparing a reset fails with, when a test sets it.
        public let prepareResetError = Recorded<BridgeError?>(nil)
        /// Where each restore, join and pairing says it stands, in order.
        public let bootstrapStates = Recorded<[BridgeBootstrapState]>([])
        /// What the app follows of the restore, join, pairing or reset it set
        /// up last.
        private let followed = FollowedSetup()
        /// The handle of the library `wiring` opened last.
        public let openedHandle = Recorded<FakeAppHandle?>(nil)
        /// What a read of the libraries throws, when a test sets it.
        public let listLibrariesFailure = Recorded<BridgeError?>(nil)
        /// The removal an earlier run left unfinished, when a test sets one.
        public let leftRemoval = Recorded<BridgeUnfinishedRemoval?>(nil)
        /// What removing a library that opens leaves on the device, when a
        /// test sets it.
        public let removalLeaves = Recorded<BridgeUnfinishedRemoval?>(nil)
        /// What finishing the removals leaves, when a test sets it.
        public let finishingLeaves = Recorded<BridgeUnfinishedRemoval?>(nil)
        /// The setup the last `finishRemovals` call received.
        private let finishingSetup = Recorded<FakeLibrarySetup?>(nil)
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

        /// The reset of a library on this device, which the caller confirms
        /// after the person accepted its warning. Each confirmation answers
        /// as `bootstrapError` and `bootstrapResult` say, the one that signs
        /// in as `answerSigningIn` does.
        open override func prepareDeviceReset(
            libraryId: String,
            deviceName: String
        ) throws -> BridgeDeviceReset {
            line.record("prepareDeviceReset", "\(libraryId), \(deviceName)")
            if let error = prepareResetError.value { throw error }
            return FakeDeviceReset(
                confirm: { [self] in
                    try await answerBootstrap("confirmDeviceReset", libraryId)
                },
                confirmSignedIn: { [self] cancellation in
                    try await answerSigningIn(
                        "confirmDeviceResetSignedIn",
                        libraryId,
                        cancellation: cancellation
                    )
                }
            )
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

        /// The finishing of a reset or restore that stopped partway, which
        /// answers as `bootstrapError` and `bootstrapResult` say.
        open override func resumeReplacement(
            libraryId: String,
            by: BridgeReplacedBy,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            try await answerBootstrap("resumeReplacement", libraryId)
        }

        /// The finishing of a reset after signing in again, which answers as
        /// `answerSigningIn` does.
        open override func finishResetSignedIn(
            libraryId: String,
            setup: BridgeLibrarySetup,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            try await answerSigningIn(
                "finishResetSignedIn",
                libraryId,
                cancellation: cancellation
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

        /// A removal an earlier run left unfinished.
        open override func unfinishedRemoval() async throws
            -> BridgeUnfinishedRemoval?
        {
            try await line.cancellableRead("unfinishedRemoval") {
                [leftRemoval] in leftRemoval.value
            }
        }

        /// Whether removing the closed library holds unsent changes, which
        /// the fake answers as none. The read ends as cancelled once the app
        /// cancels its task, as core's does.
        open override func unsentBeforeRemoval(
            libraryId: String,
            opening: BridgeLibraryOpening
        ) async throws -> Bool {
            try await line.cancellableCall("unsentBeforeRemoval", libraryId) {
                false
            }
        }

        /// The closing the last `removeUnopenableLibrary` call received.
        public let unopenableRemovalClosing =
            Recorded<BridgeLibraryClosing?>(nil)

        /// The removal of a library that can't open, which leaves it out of
        /// the listing.
        open override func removeUnopenableLibrary(
            libraryId: String,
            closing: BridgeLibraryClosing?
        ) async throws -> BridgeLibraryRemoval {
            unopenableRemovalClosing.change { $0 = closing }
            return try await line.cancellableCall(
                "removeUnopenableLibrary",
                libraryId
            ) {
                leave(libraryId)
                return .removed
            }
        }

        /// The end of a removal that stopped partway, which leaves the library
        /// out of the listing.
        open override func finishDeletion(
            libraryId: String,
            closing: BridgeLibraryClosing?
        ) async throws -> BridgeLibraryRemoval {
            try await line.cancellableCall("finishDeletion", libraryId) {
                leave(libraryId)
                return .removed
            }
        }

        /// The end of every recorded removal, of which the fake records
        /// none: it removes them all, unless `finishingLeaves` says what
        /// remains.
        open override func finishRemovals(setup: BridgeLibrarySetup)
            async throws -> BridgeLibraryRemoval
        {
            finishingSetup.change { $0 = setup as? FakeLibrarySetup }
            return try await line.cancellableCall("finishRemovals") {
                [finishingLeaves] in
                finishingLeaves.value.map { .unfinished(removal: $0) }
                    ?? .removed
            }
        }

        /// The finishing of removals now runs `step`, once the test hands the
        /// answer on.
        public func showFinishingStep(_ step: BridgeSetupProgress) {
            guard let steps = finishingSetup.value?.steps.value else {
                line.fail("No finishing of removals follows its steps")
                return
            }
            steps.owe([
                BridgeFastValueChange(
                    key: Data(),
                    value: .setupProgress(progress: step)
                )
            ])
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
        private func answerSigningIn(
            _ name: String,
            _ libraryId: String,
            cancellation: BridgeCancellation
        ) async throws -> BridgeBootstrapResult {
            moveBootstrap(
                to: BridgeBootstrapState(
                    status: .signingIn(provider: .dropbox),
                    cancellable: true
                )
            )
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
                        libraryId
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
        private func answerBootstrap(
            _ name: String,
            _ arguments: String
        ) async throws -> BridgeBootstrapResult {
            try await line.cancellableCall(name, arguments) {
                [line, bootstrapError, bootstrapResult] in
                if let error = bootstrapError.value { throw error }
                guard let result = bootstrapResult.value else {
                    throw line.fail("The test gave no answer for \(name)")
                }
                return result
            }
        }

        // MARK: Progress objects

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
            HostWiring(
                openProgress: { [self] in openProgress() },
                closingSteps: { [self] in closingSteps() },
                setupSteps: { [self] in setupSteps() },
                resetSteps: { [self] in resetSteps() },
                unanswered: line.unanswered,
                openHandle: { [self] libraryId, _, _ in
                    let pages = albums(libraryId)
                    let handle = FakeAppHandle(
                        line: line,
                        albumRows: pages.map(\.appearance),
                        albumPages: pages,
                        members: members(libraryId),
                        transfers: transfers(libraryId),
                        libraryId: libraryId,
                        removed: { [self] in leave(libraryId) }
                    )
                    handle.removalLeaves.change { $0 = removalLeaves.value }
                    openedHandle.change { $0 = handle }
                    return handle
                }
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
