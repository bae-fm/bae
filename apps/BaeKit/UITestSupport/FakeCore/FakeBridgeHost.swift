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

        /// The libraries the host lists.
        public var libraries: [BridgeLibrary] {
            get { libraryState.value }
            set { libraryState.change { $0 = newValue } }
        }

        open override func listLibraries() async throws -> BridgeLibraryListing {
            try await line.call("listLibraries") {
                BridgeLibraryListing(
                    libraries: libraries,
                    hasLibraries: !libraries.isEmpty,
                    activeNeighbors: nil
                )
            }
        }

        // MARK: Progress objects

        /// The steps of an open, which no call writes into.
        public func openProgress(
            bugReporter: any BridgeBugReporter = FakeBugReporter()
        ) -> LibraryOpenProgress {
            LibraryOpenProgress(
                opening: FakeLibraryOpening(line: line),
                bugReporter: bugReporter
            )
        }

        /// The steps of a close, which no call writes into.
        public func closingSteps(
            bugReporter: any BridgeBugReporter = FakeBugReporter()
        ) -> LibraryClosingSteps {
            LibraryClosingSteps(
                closing: FakeLibraryClosing(line: line),
                bugReporter: bugReporter
            )
        }

        /// The steps of a setup call, which no call writes into.
        public func setupSteps(
            bugReporter: any BridgeBugReporter = FakeBugReporter()
        ) -> LibrarySetupSteps {
            LibrarySetupSteps(
                setup: FakeLibrarySetup(line: line),
                bugReporter: bugReporter
            )
        }

        /// A restore or join attempt over this host, whose setups and openings
        /// are the fake's.
        @MainActor
        public func bootstrap(
            deviceName: String,
            bugReporter: any BridgeBugReporter = FakeBugReporter()
        ) -> LibraryBootstrap {
            let line = line
            return LibraryBootstrap(
                host: self,
                deviceName: deviceName,
                bugReporter: bugReporter,
                makeSetup: { FakeLibrarySetup(line: line) },
                makeOpening: { FakeLibraryOpening(line: line) }
            )
        }
    }

    /// A bug reporter that keeps what it is told, for the steps a test follows
    /// when it reads none of the bugs they report.
    public final class FakeBugReporter: BridgeBugReporter, Sendable {
        private let reports = CallLog<String>()

        public init() {}

        /// The bugs reported so far, as `operation: detail`.
        public var reported: [String] { reports.all }

        public func report(operation: String, detail: String) {
            reports.record("\(operation): \(detail)")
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
            NoopFastValueStream(line: line)
        }
    }

    /// A setup whose steps stream and states carry nothing.
    final class FakeLibrarySetup: BridgeLibrarySetup, @unchecked Sendable {
        private let line: OwedAnswers

        init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeLibrarySetup.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake setup is made by init(line:)")
        }

        override func feedSetupSteps() -> FastValueStream {
            NoopFastValueStream(line: line)
        }

        override func subscribeStates() -> SetupStatesSubscription {
            SilentSetupStates(line: line)
        }
    }

    /// A closing whose steps stream carries nothing.
    final class FakeLibraryClosing: BridgeLibraryClosing, @unchecked Sendable {
        private let line: OwedAnswers

        init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeLibraryClosing.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake closing is made by init(line:)")
        }

        override func feedClosingSteps() -> FastValueStream {
            NoopFastValueStream(line: line)
        }
    }

    /// The states of a setup, which never change: a pull waits until the
    /// caller cancels it.
    final class SilentSetupStates: SetupStatesSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgeBootstrapState>

        init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "SetupStatesSubscription")
            super.init(noHandle: SetupStatesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:)")
        }

        override func next() async throws -> BridgeBootstrapState {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
