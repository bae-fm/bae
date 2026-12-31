#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A call the screen made on the fake core: its name and its arguments, as
    /// text.
    public struct RecordedCall: Hashable, Sendable, CustomStringConvertible {
        public let name: String
        public let arguments: String

        public init(_ name: String, _ arguments: String = "") {
            self.name = name
            self.arguments = arguments
        }

        public var description: String {
            arguments.isEmpty ? name : "\(name)(\(arguments))"
        }
    }

    /// What a subscription of the fake core reads.
    public enum ReadArguments: Sendable {
        /// The subscription takes no arguments.
        case nothing
        /// The arguments of the subscription, or what the read moved to, as
        /// text.
        case of(String)

        var text: String {
            switch self {
            case .nothing: ""
            case .of(let text): text
            }
        }
    }

    /// A subscription of the fake core that is open: subscribed and not yet
    /// cancelled.
    public struct OpenFakeRead: Hashable, Sendable {
        /// The one subscription, which two of the same name and arguments
        /// tell apart.
        public let read: ObjectIdentifier
        /// Its name and what it reads.
        public let subscription: RecordedCall
    }

    /// A read of the fake core that waits in the line for its turn.
    protocol OwingRead: AnyObject {
        var number: Int { get set }
        /// The kind of read, such as `AlbumPlaceSubscription`.
        var name: String { get }
        /// Whether an answer is owed and its reader waits for it. Called under
        /// the line's lock.
        var isOwed: Bool { get }
        /// Whether an answer is owed and its reader has yet to pull it. False
        /// while the reader takes the answer before it, which counts as on its
        /// way. Called under the line's lock.
        var owesBeforePull: Bool { get }
        /// Whether the reader waits for its next answer, whether or not one is
        /// owed. Called under the line's lock.
        var isWaiting: Bool { get }
        /// Whether the reader waits for the first answer of a read that the
        /// app counts as unanswered until it comes. Called under the line's
        /// lock.
        var waitsForFirstAnswer: Bool { get }
        /// The read while it is open. Called under the line's lock.
        var openRead: OpenFakeRead? { get }
        /// Takes the owed answer and returns what hands it to the reader. Called
        /// under the line's lock.
        func takeOwed() -> (() -> Void)?
        /// Takes the reader that waits and returns what answers it that the
        /// read was cancelled; nil when no reader waits. Called under the
        /// line's lock.
        func takeWaiting() -> (() -> Void)?
        /// What tells whether the app has taken the values the read has for
        /// its reader now, the one on its way included, or has ended the
        /// read; nil when it has no such value. Both are called under the
        /// line's lock.
        func untaken() -> (() -> Bool)?
    }

    /// The one line of answers a fake core owes, and the log of the calls its
    /// screen makes.
    ///
    /// Every answer the fake owes waits here until the test hands it on, one at
    /// a time: a read's value once its reader waits for one, and the answer of
    /// each suspending call. The test hands on a turn, waits for the screen to
    /// take it, and hands on the next. A blocking call answers at once and owes
    /// nothing.
    ///
    /// Each turn goes to the owed answer that comes first. Reads come before
    /// calls. Reads come in the order the app made them, which the line numbers
    /// at the blocking call that makes each, and fails any made off the main
    /// thread, since the numbers would then differ between runs. Calls come by
    /// name and arguments, then by arrival.
    ///
    /// An answer counts as on its way from its hand-on until the app has taken
    /// it: a read's when its reader pulls again or ends, a call's when the
    /// fake's method returns.
    ///
    /// A call that writes (`write`) takes a second turn when its change queues
    /// a read's value: it makes the change on its first, and answers once the
    /// app has taken the value, as core's saves do.
    public final class OwedAnswers: @unchecked Sendable {
        /// Every call the screen made, in the order they reached the fake.
        public let calls = CallLog<RecordedCall>()
        /// The suspending calls that no command counting in `unanswered` made
        /// (`UnansweredCommand`), in the order they reached the fake. Reads
        /// (`read`) and the waits that are no command (`cancellableCall`) are
        /// not among them. A wait can find the app settled while such a call
        /// is on its way here.
        public let uncountedCalls = CallLog<RecordedCall>()
        /// The name of each read, as `openReads` gives it, once for each time
        /// the app made it.
        public let readsMade = CallLog<String>()
        /// Screen reads and images waiting for this fake's answers.
        public let unanswered = UnansweredCount(includesInProcessTotal: false)

        private let failure = Recorded<FixtureFailure?>(nil)
        private let lock = NSLock()

        struct FixtureFailure: Error, CustomStringConvertible {
            let description: String
        }

        /// Fails the hosted test at its next check and names the request.
        @discardableResult
        public func fail(_ message: String) -> any Error {
            let error = FixtureFailure(description: message)
            failure.change { if $0 == nil { $0 = error } }
            return error
        }

        public func checkForFailure() throws {
            if let error = failure.value { throw error }
        }
        private enum Lifetime {
            case open
            /// The test closed the line; `report` takes each later read.
            case closed(report: (@Sendable (String) -> Void)?)
        }
        private var lifetime = Lifetime.open
        /// Whether the test has closed this line. Read under the line's lock.
        var isClosed: Bool {
            if case .closed = lifetime { return true }
            return false
        }
        private var reads: [any OwingRead] = []
        private var parked: [ParkedCall] = []
        private var held: Set<String> = []
        private var arrivals = 0
        private var onTheirWayNow = 0
        private var handedOnByTurn = 0
        private var lastHandedOn: [RecordedCall] = []
        private var owedNow = 0
        private var owedBeforePullNow = 0
        private var waitingNow = 0
        private var firstAnswersAwaitedNow = 0
        private var imagesOwedNow = 0
        /// What the line owes and has on its way, for a wait that reads them
        /// under observation. Written after each change, outside the lock, so
        /// that no observer runs under it.
        private let counts = Recorded(
            Counts(
                version: 0,
                owed: 0,
                onTheirWay: 0,
                owedBeforePull: 0,
                waiting: 0,
                firstAnswersAwaited: 0,
                imagesOwed: 0
            )
        )
        private var version = 0

        private struct Counts: Equatable, Sendable {
            var version: Int
            var owed: Int
            var onTheirWay: Int
            var owedBeforePull: Int
            var waiting: Int
            var firstAnswersAwaited: Int
            var imagesOwed: Int
        }

        public init() {}

        /// Every subscription open now, in the order the app first made each.
        /// A wait that reads this rechecks as a read opens or ends.
        public var openReads: [OpenFakeRead] {
            _ = counts.value
            return lock.withLock { reads.compactMap(\.openRead) }
        }

        /// The calls that wait in the line for their answer, held ones
        /// included.
        public var waitingCalls: [RecordedCall] {
            lock.withLock {
                parked.map { RecordedCall($0.name, $0.arguments) }
            }
        }

        /// The open reads whose reader waits for a value, owed or not.
        public var waitingReads: [RecordedCall] {
            lock.withLock {
                reads.filter { $0.isWaiting }
                    .compactMap { $0.openRead?.subscription }
            }
        }

        /// How many answers wait in the line, held calls and reads apart.
        public var owed: Int { counts.value.owed }

        /// How many reads have an answer owed that their reader has yet to
        /// pull, such as the first of a read whose task has not started.
        public var owedBeforePull: Int { counts.value.owedBeforePull }

        /// How many readers wait for a value, owed or not.
        public var readersWaiting: Int { counts.value.waiting }

        /// How many readers wait for the first answer of a read that the app
        /// counts as unanswered until it comes: the app's reads that wait in
        /// the fake.
        public var firstAnswersAwaited: Int {
            counts.value.firstAnswersAwaited
        }

        /// How many image fetches wait in the line for their answer, held ones
        /// included: the app's images that wait for a picture wait for such a
        /// call.
        public var imagesOwed: Int { counts.value.imagesOwed }

        /// How many answers the line handed on and the app has not taken.
        public var onTheirWay: Int { counts.value.onTheirWay }

        /// How many answers `handOnNext` has handed on.
        var answersHandedOn: Int { lock.withLock { handedOnByTurn } }

        /// The last ten calls and reads that `handOnNext` answered, the
        /// latest last.
        var lastAnswered: [RecordedCall] { lock.withLock { lastHandedOn } }

        /// Whether the fake owes nothing and every answer it handed on has been
        /// taken.
        public var isSettled: Bool {
            owed == 0 && owedBeforePull == 0 && onTheirWay == 0
        }

        /// Hands on the owed answer that comes first, and returns whether there
        /// was one.
        @discardableResult
        public func handOnNext() -> Bool {
            let handed: (() -> Void)? = locking {
                if let read = takeOwedRead(where: { !held.contains($0) }) {
                    countTurn(of: read.answered)
                    return read.resume
                }
                let waiting = parked.enumerated()
                    .filter { isOwed($0.element) }
                guard
                    let next = waiting.min(by: { left, right in
                        let (a, b) = (left.element, right.element)
                        return (a.name, a.arguments, a.arrival)
                            < (b.name, b.arguments, b.arrival)
                    })
                else { return nil }
                onTheirWayNow += 1
                let call = parked.remove(at: next.offset)
                countTurn(of: RecordedCall(call.name, call.arguments))
                recount()
                return {
                    call.command?.changeWaits(by: -1)
                    call.resume.resume()
                }
            }
            handed?()
            return handed != nil
        }

        /// Closes the fake's line when its test ends. Pending and later
        /// pulls and calls receive cancellation.
        public func close(reportLateRead: (@Sendable (String) -> Void)? = nil) {
            let (waitingReads, waitingCalls) = locking {
                if !isClosed {
                    lifetime = .closed(report: reportLateRead)
                }
                let waitingReads = reads.compactMap { $0.takeWaiting() }
                let waitingCalls = parked
                reads.removeAll()
                parked.removeAll()
                recount()
                return (waitingReads, waitingCalls)
            }
            for resume in waitingReads { resume() }
            for call in waitingCalls {
                call.command?.changeWaits(by: -1)
                call.resume.resume(throwing: CancellationError())
            }
        }

        /// Hands on every answer that is owed now, in turn order, and returns
        /// how many. For a test that counts no work and does not wait for the
        /// screen between answers.
        @discardableResult
        public func handOnEverythingOwed() -> Int {
            var count = 0
            while handOnNext() { count += 1 }
            return count
        }

        /// Holds the answers of calls named `name`: the line owes none of them
        /// and `handOnNext` passes over them, until `handOnHeld` hands one on.
        /// A test that shows the screen while a call runs, such as a busy row,
        /// holds that call. A held write makes its change at that release, and
        /// the hold does not cover its second turn.
        public func hold(call name: String) {
            locking {
                held.insert(name)
                recount()
            }
        }

        /// Ends the hold on calls named `name`: the line owes their answers
        /// again, in its own order.
        public func release(call name: String) {
            locking {
                held.remove(name)
                recount()
            }
        }

        /// Hands on the answer of the first write named `name` that made its
        /// change and waits for the app to take the reads' values, ahead of
        /// those values, as core can answer a write before a live query reruns.
        /// Returns whether there was one.
        @discardableResult
        public func handOnWritten(call name: String) -> Bool {
            handOnParked {
                guard case .valuesTaken = $0.waitsFor else { return false }
                return $0.name == name
            }
        }

        /// Hands on the answer of the first held call named `name` that arrived
        /// and is ready, and returns whether there was one.
        @discardableResult
        public func handOnHeld(call name: String) -> Bool {
            handOnParked {
                guard case .firstTurn(let isReady) = $0.waitsFor
                else { return false }
                return $0.name == name && held.contains(name) && isReady()
            }
        }

        /// Hands on the answer of the first parked call that `matches`, and
        /// returns whether there was one. `matches` runs under the lock.
        private func handOnParked(
            where matches: (ParkedCall) -> Bool
        ) -> Bool {
            let handed: (() -> Void)? = locking {
                guard let index = parked.firstIndex(where: matches)
                else { return nil }
                onTheirWayNow += 1
                let call = parked.remove(at: index)
                recount()
                return {
                    call.command?.changeWaits(by: -1)
                    call.resume.resume()
                }
            }
            handed?()
            return handed != nil
        }

        /// Each of these calls answers an ask of the image store (`ImageAsk`):
        /// the load of a picture, or a viewer's read of a picture's tile
        /// levels or of one tile. The pictures sheet reads `sourcePictureBytes`
        /// too, with no ask.
        enum ImageFetch: String {
            case fetchLibraryImageBytes, fetchReleaseImageBytes
            case fetchRemoteImageBytes, fetchCatalogCoverBytes, picture, avatar
            case sourcePictureBytes, pictureTiles, pictureTile
        }

        typealias Resume = CheckedContinuation<Void, any Error>

        /// Whether the task that made a cancellable call was cancelled, and the
        /// arrival of the call while it waits in the line. Read and written
        /// under the line's lock.
        private final class CallCancel: @unchecked Sendable {
            var isCancelled = false
            var arrival: Int?
        }

        private struct ParkedCall {
            let name: String
            let arguments: String
            let arrival: Int
            let resume: Resume
            /// The command whose task made the call, which counts as waiting
            /// in the fake until the call's answer is handed on.
            let command: UnansweredCommand?
            let waitsFor: CallWait
        }

        /// What a parked call waits for before the line owes it its answer.
        private enum CallWait {
            /// The call waits for its first turn, which it can take once
            /// `isReady` is true. Called under the line's lock.
            case firstTurn(isReady: @Sendable () -> Bool)
            /// A write made its change and waits for the app to take each
            /// value of it (`OwingRead.untaken`).
            case valuesTaken([() -> Bool])
        }
    }

    extension OwedAnswers {
        // MARK: Calls

        /// A suspending call reached the fake: records it, waits for its turn,
        /// and returns `answer`, whose thrown error is the bridge error the
        /// call answers. The call counts as on its way until this returns.
        public func call<Value: Sendable>(
            _ name: String,
            _ arguments: String = "",
            answer: @Sendable () throws -> Value
        ) async throws -> Value {
            try await call(name, arguments, whenParked: {}, answer: answer)
        }

        /// Queues the call and changes the read it acts on under the same lock.
        /// `isCommand` is false for a screen's read (`read`). The line owes
        /// the answer once `isReady`, which it calls under its lock, is true.
        func call<Value: Sendable>(
            _ name: String,
            _ arguments: String,
            isCommand: Bool = true,
            isReady: @escaping @Sendable () -> Bool = { true },
            whenParked: @Sendable () -> Void,
            answer: @Sendable () throws -> Value
        ) async throws -> Value {
            try await waitForCall(
                name,
                arguments,
                isCommand: isCommand,
                isReady: isReady,
                whenParked: whenParked
            )
            defer { locking { onTheirWayNow -= 1 } }
            return try answer()
        }

        /// A suspending call that writes the library's rows, a bridge `save`:
        /// records it, waits for its turn, and makes `change` to the fake's
        /// state, whose thrown error is the bridge error the call answers.
        ///
        /// As core's saves do, it returns once the app has taken what the
        /// change queued. When a reader then waits for a value, or has one on
        /// its way, the write goes back in the line behind the reads, and the
        /// line owes its answer once each of those readers has taken its
        /// values and pulled again, or its read has ended. Otherwise it
        /// answers in the turn that made the change.
        public func write<Value: Sendable>(
            _ name: String,
            _ arguments: String = "",
            change: @Sendable () throws -> Value
        ) async throws -> Value {
            try await write(name, arguments, cancel: nil, change: change)
        }

        /// The sequence of `write` and `cancellableWrite`, whose `cancel` can
        /// end either wait.
        private func write<Value: Sendable>(
            _ name: String,
            _ arguments: String,
            cancel: CallCancel?,
            change: @Sendable () throws -> Value
        ) async throws -> Value {
            let arrival = try await waitForCall(
                name,
                arguments,
                cancel: cancel
            )
            return try await answerAfterReads(
                Result { try change() },
                name,
                arguments,
                arrival: arrival,
                cancel: cancel
            )
        }

        /// `read` for an answer that makes and registers a read on the main
        /// actor before it returns.
        @MainActor
        func readOnMainActor<Value: Sendable>(
            _ name: String,
            _ arguments: String,
            answer: @MainActor () throws -> Value
        ) async throws -> Value {
            try await waitForCall(name, arguments, isCommand: false)
            defer { locking { onTheirWayNow -= 1 } }
            return try answer()
        }

        /// `cancellableWrite` for a change that is made on the main actor.
        @MainActor
        public func cancellableWriteOnMainActor<Value: Sendable>(
            _ name: String,
            _ arguments: String,
            change: @MainActor () throws -> Value
        ) async throws -> Value {
            let cancel = CallCancel()
            return try await withTaskCancellationHandler {
                let arrival = try await waitForCall(
                    name,
                    arguments,
                    cancel: cancel
                )
                return try await answerAfterReads(
                    Result { try change() },
                    name,
                    arguments,
                    arrival: arrival,
                    cancel: cancel
                )
            } onCancel: {
                end(cancel)
            }
        }

        /// Waits for a turn to send the app something while the call `name`
        /// runs, such as core's request for a code. The screen made no call
        /// for it, so no log of calls records it. A cancel of the call's task
        /// ends the wait, as `cancellableCall`'s does.
        public func waitToSend(_ name: String, _ arguments: String) async throws
        {
            try await waitForCancellableCall(
                name,
                arguments,
                isCommand: false,
                isRecorded: false
            )
            locking { onTheirWayNow -= 1 }
        }

        /// Waits in the line for a turn of the call `name`, and records the
        /// call when `isRecorded`. Returns its arrival.
        @discardableResult
        private func waitForCall(
            _ name: String,
            _ arguments: String,
            isCommand: Bool = true,
            isRecorded: Bool = true,
            isReady: @escaping @Sendable () -> Bool = { true },
            whenParked: () -> Void = {},
            cancel: CallCancel? = nil
        ) async throws -> Int {
            let command = UnansweredCommand.current
            if isCommand, command?.counts(in: unanswered) != true {
                uncountedCalls.record(RecordedCall(name, arguments))
            }
            var arrival = 0
            try await withCheckedThrowingContinuation {
                (continuation: Resume) in
                let (queued, notify) = locking {
                    let notify: () -> Void =
                        isRecorded
                        ? calls.recordBeforeNotifying(
                            RecordedCall(name, arguments)
                        )
                        : {}
                    guard !isClosed, cancel?.isCancelled != true else {
                        return (false, notify)
                    }
                    arrivals += 1
                    arrival = arrivals
                    cancel?.arrival = arrivals
                    parked.append(
                        ParkedCall(
                            name: name,
                            arguments: arguments,
                            arrival: arrivals,
                            resume: continuation,
                            command: command,
                            waitsFor: .firstTurn(isReady: isReady)
                        )
                    )
                    whenParked()
                    recount()
                    return (true, notify)
                }
                if queued { command?.changeWaits(by: 1) }
                notify()
                if !queued {
                    continuation.resume(throwing: CancellationError())
                }
            }
            return arrival
        }

        /// A write that made its change goes back in the line until the app
        /// has taken the values the reads have for their readers now, and then
        /// answers `result`, what the change returned or threw. While it waits
        /// there, the line does not count it as on its way. Answers at once
        /// when the reads have none, and throws `CancellationError` when the
        /// line closes or `cancel` ends the wait.
        private func answerAfterReads<Value: Sendable>(
            _ result: Result<Value, any Error>,
            _ name: String,
            _ arguments: String,
            arrival: Int,
            cancel: CallCancel? = nil
        ) async throws -> Value {
            let command = UnansweredCommand.current
            try await withCheckedThrowingContinuation {
                (continuation: Resume) in
                let next: () -> Void = locking {
                    let untaken = reads.compactMap { $0.untaken() }
                    guard !untaken.isEmpty else {
                        return { continuation.resume() }
                    }
                    onTheirWayNow -= 1
                    guard cancel?.isCancelled != true else {
                        return {
                            continuation.resume(throwing: CancellationError())
                        }
                    }
                    parked.append(
                        ParkedCall(
                            name: name,
                            arguments: arguments,
                            arrival: arrival,
                            resume: continuation,
                            command: command,
                            waitsFor: .valuesTaken(untaken)
                        )
                    )
                    recount()
                    return { command?.changeWaits(by: 1) }
                }
                next()
            }
            defer { locking { onTheirWayNow -= 1 } }
            return try result.get()
        }

        /// A blocking call reached the fake: records it. It owes nothing.
        public func record(_ name: String, _ arguments: String = "") {
            let notify = lock.withLock {
                calls.recordBeforeNotifying(RecordedCall(name, arguments))
            }
            notify()
        }
    }

    extension OwedAnswers {
        // MARK: Reads

        /// Numbers `slot` at the blocking call that makes its read, once. A
        /// read made off the main thread fails, naming its name.
        func register(
            _ slot: any OwingRead,
            named name: String,
            answeringCall: Bool = false
        ) {
            let finish = locking { () -> (() -> Void)? in
                if case .closed(let report) = lifetime {
                    let resume = slot.takeWaiting()
                    return {
                        let message =
                            "The fake core received the \(name) read after the test closed its answer line"
                        self.fail(message)
                        report?(message)
                        resume?()
                    }
                }
                precondition(
                    answeringCall || Thread.isMainThread,
                    "the fake core read \(name) was made off the main thread, where the order of its answers would differ between runs"
                )
                guard !reads.contains(where: { $0 === slot }) else {
                    return nil
                }
                slot.number = reads.count
                reads.append(slot)
                recount()
                return nil
            }
            finish?()
        }

        /// Takes the owed answer of the first screen read whose name passes
        /// `matches`, counts it on its way, and returns what hands it to its
        /// reader. Call under the lock.
        private func takeOwedRead(where matches: (String) -> Bool)
            -> (answered: RecordedCall, resume: () -> Void)?
        {
            for read in reads where matches(read.name) {
                guard let open = read.openRead, let resume = read.takeOwed()
                else { continue }
                onTheirWayNow += 1
                recount()
                return (open.subscription, resume)
            }
            return nil
        }

        /// Counts a turn that `handOnNext` gave to `answered`. Call under the
        /// lock.
        private func countTurn(of answered: RecordedCall) {
            handedOnByTurn += 1
            lastHandedOn = lastHandedOn.suffix(9) + [answered]
        }

        /// Whether the line owes `call` its answer now: a call that waits for
        /// its first turn once it is ready, unless the test holds its name,
        /// and a write that made its change once the app has taken what it
        /// waits for. Call under the lock.
        private func isOwed(_ call: ParkedCall) -> Bool {
            switch call.waitsFor {
            case .firstTurn(let isReady):
                return !held.contains(call.name) && isReady()
            case .valuesTaken(let untaken):
                return untaken.allSatisfy { $0() }
            }
        }

        /// Counts again what the line owes. Call under the lock after a change
        /// of what waits.
        func recount() {
            let unheld = reads.filter { !held.contains($0.name) }
            let readsOwed = unheld.filter { $0.isOwed }.count
            let callsOwed = parked.filter { isOwed($0) }
            owedNow = readsOwed + callsOwed.count
            imagesOwedNow = parked.count {
                ImageFetch(rawValue: $0.name) != nil
            }
            owedBeforePullNow = unheld.filter { $0.owesBeforePull }.count
            waitingNow = reads.filter { $0.isWaiting }.count
            firstAnswersAwaitedNow =
                reads.filter { $0.waitsForFirstAnswer }
                .count
        }

        /// Runs `body` under the line's lock, then publishes the counts.
        private func locking<Result>(_ body: () throws -> Result) rethrows
            -> Result
        {
            let result = try lock.withLock(body)
            let now = lock.withLock {
                version += 1
                return Counts(
                    version: version,
                    owed: owedNow,
                    onTheirWay: onTheirWayNow,
                    owedBeforePull: owedBeforePullNow,
                    waiting: waitingNow,
                    firstAnswersAwaited: firstAnswersAwaitedNow,
                    imagesOwed: imagesOwedNow
                )
            }
            // A later change may publish first; the newest version wins.
            counts.change { if now.version > $0.version { $0 = now } }
            return result
        }

        func locked<Result>(_ body: () throws -> Result) rethrows -> Result {
            try locking(body)
        }

        /// A read's answer was handed on outside `handOnNext`. Call under the
        /// lock.
        func handedOn() {
            onTheirWayNow += 1
        }

        /// A reader took the answer last handed on to it.
        func answerTaken() {
            onTheirWayNow -= 1
        }
    }

    extension OwedAnswers {
        /// Holds the answers of reads named `name`: the line owes none of them
        /// and `handOnNext` passes over them, until `handOn(read:)` hands one
        /// on. A test that acts before a read answers holds that read.
        public func hold(read name: String) {
            hold(call: name)
        }

        /// Hands on the owed answer of the first read named `name`, ahead of
        /// the answers that come before it, and returns whether there was
        /// one.
        @discardableResult
        public func handOn(read name: String) -> Bool {
            let handed = locking {
                takeOwedRead { $0 == name }?.resume
            }
            handed?()
            return handed != nil
        }
    }

    extension OwedAnswers {
        // MARK: Screen reads

        /// A suspending call by which a screen reads what it shows, such as
        /// its listing or a picture, as it shows. It is no command, so
        /// `uncountedCalls` leaves it out; otherwise it is as `call`.
        public func read<Value: Sendable>(
            _ name: String,
            _ arguments: String = "",
            answer: @Sendable () throws -> Value
        ) async throws -> Value {
            try await call(
                name,
                arguments,
                isCommand: false,
                whenParked: {},
                answer: answer
            )
        }

        /// `read` for a read the app may cancel, as `cancellableCall` is for
        /// `call`.
        public func cancellableRead<Value: Sendable>(
            _ name: String,
            _ arguments: String = "",
            answer: @Sendable () throws -> Value
        ) async throws -> Value {
            try await cancellableCall(
                name,
                arguments,
                isCommand: false,
                answer: answer
            )
        }
    }

    extension OwedAnswers {
        /// A suspending call that the app may cancel, as it cancels a running
        /// restore: once the task that made it is cancelled, the call leaves
        /// the line and throws `CancellationError`, as a cancelled call to
        /// core ends. Until then it waits for its turn as `call` does.
        /// `isCommand` is false for a screen's read (`cancellableRead`), and
        /// for a wait that the app starts outside any command, such as an
        /// open library's wait for a copy reset.
        public func cancellableCall<Value: Sendable>(
            _ name: String,
            _ arguments: String = "",
            isCommand: Bool = true,
            answer: @Sendable () throws -> Value
        ) async throws -> Value {
            try await waitForCancellableCall(
                name,
                arguments,
                isCommand: isCommand
            )
            defer { locking { onTheirWayNow -= 1 } }
            return try answer()
        }

        /// `write` for a call the app may cancel, as `cancellableCall` is for
        /// one: a cancel before its turn keeps `change` from being made, and
        /// one after it ends the wait for the reads.
        public func cancellableWrite<Value: Sendable>(
            _ name: String,
            _ arguments: String = "",
            change: @Sendable () throws -> Value
        ) async throws -> Value {
            let cancel = CallCancel()
            return try await withTaskCancellationHandler {
                try await write(
                    name,
                    arguments,
                    cancel: cancel,
                    change: change
                )
            } onCancel: {
                end(cancel)
            }
        }

        /// `waitForCall` for a wait that a cancel of the call's task ends
        /// with `CancellationError`.
        private func waitForCancellableCall(
            _ name: String,
            _ arguments: String,
            isCommand: Bool,
            isRecorded: Bool = true
        ) async throws {
            let cancel = CallCancel()
            _ = try await withTaskCancellationHandler {
                try await waitForCall(
                    name,
                    arguments,
                    isCommand: isCommand,
                    isRecorded: isRecorded,
                    cancel: cancel
                )
            } onCancel: {
                end(cancel)
            }
        }

        /// Ends the call `cancel` belongs to with `CancellationError`, if it
        /// waits in the line, and keeps a call that has not reached the line
        /// from waiting there.
        private func end(_ cancel: CallCancel) {
            let resume: (() -> Void)? = locking {
                cancel.isCancelled = true
                guard let arrival = cancel.arrival,
                    let index = parked.firstIndex(where: {
                        $0.arrival == arrival
                    })
                else { return nil }
                let call = parked.remove(at: index)
                recount()
                return {
                    call.command?.changeWaits(by: -1)
                    call.resume.resume(throwing: CancellationError())
                }
            }
            resume?()
        }
    }
#endif
