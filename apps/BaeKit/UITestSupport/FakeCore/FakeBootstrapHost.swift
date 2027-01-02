#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The restores, the joins, the pairings and the resets of a
    /// `FakeBridgeHost`: each answers what a test says, and moves through the
    /// states and steps that the test gives it.
    open class FakeBootstrapHost: BridgeHost, @unchecked Sendable {
        /// The answers this host owes, which the test hands on one at a time.
        public let line: OwedAnswers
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

        init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeHost.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake host is made by init(line:)")
        }

        // MARK: Resets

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

        // MARK: Restoring and joining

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
    }

    extension FakeBootstrapHost {
        // MARK: Answers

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

        /// The library that `result` prepared, for a call that answers nothing
        /// else.
        func prepared(
            by result: BridgeBootstrapResult
        ) throws -> BridgePreparedLibrary {
            guard case .prepared(let prepared) = result else {
                throw line.fail(
                    "A call was told to answer what opens no library"
                )
            }
            return prepared
        }

        // MARK: States and steps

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
    }
#endif
