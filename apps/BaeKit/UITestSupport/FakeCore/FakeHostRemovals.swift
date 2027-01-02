#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The removals of a `FakeBridgeHost`: what a test says they leave on the
    /// device, and what the last calls received.
    public final class FakeHostRemovals: Sendable {
        /// What the person should know before removing a closed library.
        public let before = Recorded(
            BridgeBeforeRemoval(holdsUnsent: false, computerAway: nil)
        )
        private let line: OwedAnswers
        /// The removal an earlier run left unfinished, when a test sets one.
        public let left = Recorded<BridgeUnfinishedRemoval?>(nil)
        /// What removing a library that opens leaves on the device, when a
        /// test sets it.
        public let leaves = Recorded<BridgeUnfinishedRemoval?>(nil)
        /// What finishing the removals leaves, when a test sets it.
        public let finishingLeaves = Recorded<BridgeUnfinishedRemoval?>(nil)
        /// What removing a library that opens fails with, when a test sets it.
        public let error = Recorded<BridgeError?>(nil)
        /// The opening the last removal of a library that opens received.
        public let opening = Recorded<BridgeLibraryOpening?>(nil)
        /// The closing the last removal received.
        public let closing = Recorded<BridgeLibraryClosing?>(nil)
        /// The setup the last finishing of removals received.
        private let finishingSetup = Recorded<FakeLibrarySetup?>(nil)

        init(line: OwedAnswers) {
            self.line = line
        }

        /// The removal that stopped before its library was deleted, which the
        /// first start of the app to find it tells of.
        func takeNotRemoved() -> BridgeUnfinishedRemoval? {
            guard let removal = left.value, !removal.filesRemain else {
                return nil
            }
            left.change { $0 = nil }
            return removal
        }

        /// The removal of `libraryId`, which opens but isn't open; `leave`
        /// takes it out of the host's listing.
        func removeClosed(
            _ libraryId: String,
            opening: BridgeLibraryOpening,
            closing: BridgeLibraryClosing,
            leave: @Sendable () -> Void
        ) async throws -> BridgeLibraryRemoval {
            self.opening.change { $0 = opening }
            self.closing.change { $0 = closing }
            return try await line.cancellableCall(
                "removeClosedLibrary",
                libraryId
            ) {
                if let failure = error.value { throw failure }
                leave()
                return leaves.value.map { .unfinished(removal: $0) }
                    ?? .removed
            }
        }

        /// The removal of `libraryId`, which can't open; `leave` takes it out
        /// of the host's listing.
        func removeUnopenable(
            _ libraryId: String,
            closing: BridgeLibraryClosing?,
            leave: @Sendable () -> Void
        ) async throws -> BridgeLibraryRemoval {
            self.closing.change { $0 = closing }
            return try await line.cancellableCall(
                "removeUnopenableLibrary",
                libraryId
            ) {
                leave()
                return .removed
            }
        }

        /// The end of the removal of `libraryId`, which `leave` takes out of
        /// the host's listing.
        func finishDeletion(
            _ libraryId: String,
            leave: @Sendable () -> Void
        ) async throws -> BridgeLibraryRemoval {
            try await line.cancellableCall("finishDeletion", libraryId) {
                leave()
                return .removed
            }
        }

        /// The end of every recorded removal, of which the fake records
        /// none: it removes them all, unless `finishingLeaves` says what
        /// remains.
        func finish(_ setup: BridgeLibrarySetup) async throws
            -> BridgeLibraryRemoval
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
#endif
