import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Observation
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// The line of answers a fake core owes: what waits in it, the order it hands
/// answers on in, and which answers count as on their way.
@MainActor
@Suite("OwedAnswers")
struct OwedAnswersTests {
    private let line = OwedAnswers()

    /// What each pull or call received, in the order they received it.
    private let received = CallLog<String>()

    /// Pulls `read` once, noting the value that arrives.
    private func pull(_ read: PullQueue<String>) {
        Task { [received] in
            if let value = try? await read.next() { received.record(value) }
        }
    }

    @Test("a read owes nothing until its test gives it a value")
    func aReadOwesNothingWithoutAValue() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        pull(read)
        try await Wait.until { line.readersWaiting == 1 }

        #expect(line.owed == 0)
        #expect(!line.handOnNext())

        read.owe("first")
        try await Wait.until { line.owed == 1 }
    }

    @Test("an owed value waits in the line until the test hands it on")
    func anOwedValueWaitsForItsTurn() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        read.owe("first")
        pull(read)
        try await Wait.until { line.owed == 1 }
        #expect(received.all.isEmpty)

        #expect(line.handOnNext())
        try await Wait.until { received.all == ["first"] }
        #expect(line.owed == 0)
    }

    @Test("a value the reader has not asked for is not owed yet")
    func aValueNobodyAsksForIsNotOwed() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        read.owe("first")

        #expect(line.owed == 0)
        #expect(!line.handOnNext())

        pull(read)
        try await Wait.until { line.owed == 1 }
    }

    @Test("a read's answer is on its way until its reader pulls again")
    func aReadAnswerIsOnItsWayUntilThePullsAgain() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        read.owe("first")
        pull(read)
        try await Wait.until { line.owed == 1 }

        #expect(line.handOnNext())
        #expect(line.onTheirWay == 1)
        #expect(!line.isSettled)
        try await Wait.until { received.all == ["first"] }
        #expect(line.onTheirWay == 1)

        pull(read)
        try await Wait.until { line.isSettled }
        #expect(line.onTheirWay == 0)
    }

    @Test("a read's answer is on its way until its read ends")
    func aReadAnswerIsOnItsWayUntilTheReadEnds() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        read.owe("first")
        pull(read)
        try await Wait.until { line.owed == 1 }
        line.handOnNext()
        try await Wait.until { received.all == ["first"] }
        #expect(line.onTheirWay == 1)

        read.cancel()

        #expect(line.isSettled)
    }

    @Test("cancelling a read answers its waiting pull that it was cancelled")
    func cancellingAnswersTheWaitingPull() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        let outcome = Task { () -> Bool in
            do {
                _ = try await read.next()
                return false
            }
            catch BridgeError.Cancelled {
                return true
            }
            catch {
                return false
            }
        }
        try await Wait.until { line.readersWaiting == 1 }

        read.cancel()

        #expect(await outcome.value)
    }

    @Test("a failed read hands its error on in its turn")
    func aFailedReadHandsItsErrorOn() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        read.owe(failure: BridgeError.Cancelled)
        let failed = Task { () -> Bool in
            do {
                _ = try await read.next()
                return false
            }
            catch {
                return true
            }
        }
        try await Wait.until { line.owed == 1 }

        line.handOnNext()

        #expect(await failed.value)
    }

    @Test("delivering a value hands it on as soon as its reader waits")
    func deliveringHandsOnAtOnce() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        read.deliver("first")
        #expect(line.owed == 0)

        pull(read)

        try await Wait.until { received.all == ["first"] }
    }

    @Test("a read made off the main thread stops, naming itself")
    func aReadMadeOffTheMainThreadStops() async throws {
        let result = await #expect(
            processExitsWith: .exitCode(StoppedProcess.exitCode),
            observing: [\.standardErrorContent]
        ) {
            StoppedProcess.exitAtTrap()
            let line = OwedAnswers()
            await Task.detached {
                _ = PullQueue<Int>(
                    line: line,
                    name: "AlbumsListViewSubscription",
                    arguments: .nothing,
                    owesFirstAnswer: true
                )
            }
            .value
        }
        let exit = try #require(result)
        let message = try #require(
            String(bytes: exit.standardErrorContent, encoding: .utf8)
        )
        #expect(
            message.contains(
                "the fake core read AlbumsListViewSubscription was made off the main thread"
            )
        )
    }
}

extension OwedAnswersTests {
    /// Calls `name` once on the line, noting its answer when it comes.
    private func call(_ name: String, _ arguments: String = "") {
        Task { [line, received] in
            do {
                let answer = try await line.call(name, arguments) {
                    "\(name)(\(arguments))"
                }
                received.record(answer)
            }
            catch { Issue.record(error) }
        }
    }

    @Test("reads come in the order the app made them, before calls")
    func readsComeInTheOrderTheyWereMade() async throws {
        let made = PullQueue<String>(
            line: line,
            arguments: .nothing,
            registered: false,
            owesFirstAnswer: true
        )
        let early = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        let late = PullQueue<String>(
            line: line,
            arguments: .nothing,
            registered: false,
            owesFirstAnswer: true
        )
        late.made()
        made.made()
        for (read, name) in [
            (made, "made last"), (early, "early"), (late, "late"),
        ] {
            read.owe(name)
            pull(read)
        }
        call("addToQueue")
        try await Wait.until { line.owed == 4 }

        var order: [String] = []
        for count in 1...4 {
            #expect(line.handOnNext())
            try await Wait.until { received.all.count == count }
            order.append(received.all[count - 1])
        }

        #expect(order == ["early", "late", "made last", "addToQueue()"])
    }

    @Test("calls come by name and arguments, then by arrival")
    func callsComeByNameAndArguments() async throws {
        call("remove", "b")
        try await Wait.until { line.calls.all.count == 1 }
        call("play", "z")
        try await Wait.until { line.calls.all.count == 2 }
        call("remove", "a")
        try await Wait.until { line.calls.all.count == 3 }
        call("remove", "a")
        try await Wait.until { line.owed == 4 }

        for count in 1...4 {
            #expect(line.handOnNext())
            try await Wait.until { received.all.count == count }
        }

        #expect(
            received.all == ["play(z)", "remove(a)", "remove(a)", "remove(b)"]
        )
        #expect(!line.handOnNext())
    }

    @Test("a call is logged with its arguments when it reaches the fake")
    func aCallIsLogged() async throws {
        call("rename", "Library")
        try await Wait.until { line.calls.all.count == 1 }
        line.record("setLocalTimeZone", "UTC")

        #expect(
            line.calls.all == [
                RecordedCall("rename", "Library"),
                RecordedCall("setLocalTimeZone", "UTC"),
            ]
        )
        #expect(
            line.calls.all.map(\.description) == [
                "rename(Library)", "setLocalTimeZone(UTC)",
            ]
        )
    }

    @Test("a call's answer is on its way until the fake's method returns")
    func aCallAnswerIsOnItsWayUntilItReturns() async throws {
        let seen = CallLog<Int>()
        Task { [line, received] in
            do {
                let answer = try await line.call("rename") {
                    seen.record(line.onTheirWay)
                    return "renamed"
                }
                received.record(answer)
            }
            catch { Issue.record(error) }
        }
        try await Wait.until { line.owed == 1 }

        line.handOnNext()
        try await Wait.until { received.all == ["renamed"] }

        #expect(seen.all == [1])
        try await Wait.until { line.isSettled }
    }

    @Test("a call answers the error its answer throws")
    func aCallAnswersItsError() async throws {
        let failed = Task { [line] () -> Bool in
            do {
                _ = try await line.call("rename") { () throws -> String in
                    throw BridgeError.Cancelled
                }
                return false
            }
            catch {
                return true
            }
        }
        try await Wait.until { line.owed == 1 }

        line.handOnNext()

        #expect(await failed.value)
        try await Wait.until { line.isSettled }
    }

    @Test("a held call is passed over until the test hands it on by itself")
    func aHeldCallWaitsForItsOwnStep() async throws {
        line.hold(call: "play")
        call("play")
        try await Wait.until { line.calls.all.count == 1 }
        call("rename")
        try await Wait.until { line.owed == 1 && line.calls.all.count == 2 }

        #expect(line.handOnNext())
        try await Wait.until { received.all == ["rename()"] }
        #expect(!line.handOnNext())
        #expect(line.owed == 0)

        #expect(line.handOnHeld(call: "play"))
        try await Wait.until { received.all == ["rename()", "play()"] }
        #expect(!line.handOnHeld(call: "play"))
    }

    @Test(
        "a command counts while it runs in the app, not while its call waits in the fake"
    )
    func aCommandCountsWhileItRuns() async throws {
        line.hold(call: "play")
        UnansweredCommand.task(counting: line.unanswered) {
            [line, received] in
            let answer = try? await line.call("play") { "play()" }
            received.record(answer ?? "cancelled")
        }
        #expect(line.unanswered.value == 1)
        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) != nil)

        try await Wait.until { line.calls.all.count == 1 }
        #expect(line.unanswered.value == 0)
        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) == nil)

        #expect(line.handOnHeld(call: "play"))
        try await Wait.until {
            received.all == ["play()"] && line.unanswered.value == 0
        }
    }

    @Test(
        "a command that another command starts is part of it",
        arguments: [true, false]
    )
    func aCommandCountsWithTheCommandItStarts(inNewTask: Bool) async throws {
        line.hold(call: "play")
        UnansweredCommand.task(counting: line.unanswered) {
            [line, received] in
            let play = { @MainActor @Sendable in
                let answer = try? await line.call("play") { "play()" }
                received.record(answer ?? "cancelled")
            }
            if inNewTask {
                UnansweredCommand.task(counting: line.unanswered, play)
            }
            else {
                await UnansweredCommand.run(counting: line.unanswered, play)
            }
        }
        try await Wait.until { line.calls.all.count == 1 }
        #expect(line.unanswered.value == 0)

        #expect(line.handOnHeld(call: "play"))
        try await Wait.until {
            received.all == ["play()"] && line.unanswered.value == 0
        }
    }

    @Test(
        "a command that waits its turn behind a queued write is part of it"
    )
    func aCommandThatWaitsItsTurnIsPartOfTheWrite() async throws {
        line.hold(call: "rename")
        let writes = SerialCommands()
        let press = { @MainActor [line, received] (name: String) in
            UnansweredCommand.task(counting: line.unanswered) {
                await writes.enqueue(counting: line.unanswered) {
                    let answer = try? await line.call("rename", name) { name }
                    received.record(answer ?? "cancelled")
                }
                .value
            }
        }
        _ = press("first")
        try await Wait.until { line.calls.all.count == 1 }
        #expect(line.unanswered.value == 0)

        _ = press("second")
        #expect(line.unanswered.value == 1)
        try await Wait.until { line.unanswered.value == 0 }
        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) == nil)

        #expect(line.handOnHeld(call: "rename"))
        try await Wait.until { line.calls.all.count == 2 }
        #expect(line.handOnHeld(call: "rename"))
        try await Wait.until {
            received.all == ["first", "second"] && line.unanswered.value == 0
        }
    }

    @Test("a subscription a command opens is no part of it")
    func aSubscriptionACommandOpensIsNoPartOfIt() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: false
        )
        let opened =
            Recorded<ScreenSubscription<PulledValues<String>>?>(nil)
        UnansweredCommand.task(counting: line.unanswered) {
            opened.change {
                $0 = ScreenSubscription(
                    PulledValues(
                        read: { try await read.next() },
                        cancel: { read.cancel() }
                    ),
                    onValue: { _ in },
                    onError: { _ in }
                )
            }
        }

        try await Wait.until {
            opened.value != nil && line.unanswered.commandsRunning == 0
        }
        opened.value?.stop()
    }

    @Test(
        "a call is uncounted unless its command counts in the fake's count",
        arguments: [true, false]
    )
    func aCallIsCountedInTheFakesCount(inTheFake: Bool) async throws {
        line.hold(call: "play")
        let count = inTheFake ? line.unanswered : UnansweredCount()
        UnansweredCommand.task(counting: count) { [line, received] in
            let answer = try? await line.call("play") { "play()" }
            received.record(answer ?? "cancelled")
        }
        try await Wait.until { line.calls.all.count == 1 }

        #expect(line.uncountedCalls.all.count == (inTheFake ? 0 : 1))

        #expect(line.handOnHeld(call: "play"))
        try await Wait.until { received.all == ["play()"] }
    }

    @Test("a screen's read is never an uncounted call")
    func aReadIsNoCommand() async throws {
        let task = Task { [line] in
            try await line.read("listing") { "listed" }
        }
        try await Wait.until { line.calls.all.count == 1 }

        #expect(line.uncountedCalls.all.isEmpty)

        #expect(line.handOnNext())
        #expect(try await task.value == "listed")
    }

    @Test("the app's cancel ends a read, which is no command")
    func aCancelEndsACancellableRead() async throws {
        let task = Task { [line] in
            try await line.cancellableRead("listing") {
                "listed"
            }
        }
        try await Wait.until { line.calls.all.count == 1 }

        task.cancel()

        await #expect(throws: CancellationError.self) { try await task.value }
        #expect(line.waitingCalls.isEmpty)
        #expect(line.uncountedCalls.all.isEmpty)
    }

    @Test("a command that its task goes on after counts until it ends")
    func aCommandItsTaskGoesOnAfterCountsUntilItEnds() async throws {
        let unanswered = line.unanswered
        let task = UnansweredCommand.task(counting: unanswered) {
            unanswered.commandsRunning
        } then: { ended in
            #expect((try? ended.get()) == 1)
            #expect(unanswered.commandsRunning == 0)
        }
        #expect(unanswered.commandsRunning == 1)

        await task.value
    }

    @Test("what follows a command starts before a wait finds no command")
    func whatFollowsStartsBeforeAWaitFindsNoCommand() async throws {
        let unanswered = line.unanswered
        let followed = CallLog<String>()
        let waitFound = CallLog<[String]>()
        // A command that suspends, as a read of core does.
        let task = UnansweredCommand.task(counting: unanswered) {
            await Task.yield()
        } then: { _ in
            followed.record("followed")
        }
        // A wait for the app to settle looks in a turn of the main actor
        // after a change of the count, as this does.
        withObservationTracking {
            _ = unanswered.commandsRunning
        } onChange: {
            Task { @MainActor in waitFound.record(followed.all) }
        }

        await task.value
        try await Wait.until { !waitFound.all.isEmpty }
        #expect(waitFound.all == [["followed"]])
    }

    @Test("a cancel of the task reaches the command it goes on after")
    func aCancelReachesTheCountedCommand() async throws {
        // The command waits on a stream that never yields, which a cancel
        // ends.
        let (never, _) = AsyncStream<Void>.makeStream()
        let task = UnansweredCommand.task(counting: line.unanswered) {
            for await _ in never {}
            try Task.checkCancellation()
        } then: { ended in
            #expect(throws: CancellationError.self) { try ended.get() }
        }
        task.cancel()

        await task.value
        #expect(line.unanswered.commandsRunning == 0)
    }

    @Test("a command that runs keeps the app unsettled while a read waits")
    func aCommandCountsBesideAWaitingRead() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        pull(read)
        try await Wait.until { line.readersWaiting == 1 }
        let (gate, open) = AsyncStream<Void>.makeStream()
        UnansweredCommand.task(counting: line.unanswered) {
            for await _ in gate { break }
        }

        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) != nil)

        open.finish()
        try await Wait.until {
            FakeSettling.pendingWork(line: line, windowWork: nil) == nil
        }
    }

    @Test(
        "a value the fake owes keeps the app unsettled until its reader pulls"
    )
    func anOwedValueKeepsTheAppUnsettledUntilItsReaderPulls() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: false
        )
        read.owe("first")
        // The first pull waits at its gate, on its way to the fake.
        let gate = FetchGate()
        let subscription = ScreenSubscription(
            changesOf: PulledValues(
                read: {
                    await gate.pass()
                    return try await read.next()
                },
                cancel: { read.cancel() }
            ),
            unanswered: nil,
            onValue: { [received] in received.record($0) },
            onError: { Issue.record($0) }
        )
        #expect(
            try FakeSettling.unsettled(line: line, windowWork: nil) != nil
        )

        await gate.open()
        try await Wait.until {
            try FakeSettling.unsettled(line: line, windowWork: nil) == nil
        }
        #expect(received.all == ["first"])
        subscription.stop()
    }

    @Test("a read that took its first answer hides no read outside the fake")
    func anAnsweredReadHidesNoOtherRead() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        let firstValue = ScreenReads.FirstValue(count: line.unanswered)
        Task { [received] in
            while let value = try? await read.next() {
                firstValue.answered()
                received.record(value)
            }
        }
        read.deliver("first")
        try await Wait.until {
            received.all == ["first"] && line.onTheirWay == 0
                && line.readersWaiting == 1
        }
        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) == nil)

        let outside = ScreenReads.FirstValue(count: line.unanswered)
        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) != nil)

        outside.answered()
        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) == nil)
        read.cancel()
    }

    @Test("a read that moves waits in the fake for a first answer again")
    func aMovedReadWaitsForAFirstAnswerAgain() async throws {
        let read = PullQueue<String>(
            line: line,
            arguments: .of("one"),
            owesFirstAnswer: true
        )
        Task { [received] in
            while let value = try? await read.next() {
                received.record(value)
            }
        }
        read.deliver("first")
        try await Wait.until {
            received.all == ["first"] && line.onTheirWay == 0
                && line.readersWaiting == 1
        }

        // The app counts the moved read until its first answer.
        read.reads("two")
        let moved = ScreenReads.FirstValue(count: line.unanswered)
        read.owe("second")

        #expect(FakeSettling.pendingWork(line: line, windowWork: nil) == nil)
        moved.answered()
        read.cancel()
    }

    @Test("a Storage selection read that moves waits for no first answer")
    func aMovedStorageSelectionReadAwaitsNoFirstAnswer() async throws {
        let handle = FakeAppHandle()
        defer { handle.line.close() }
        let read = handle.transfers()
            .subscribeStorageSelection(filter: .all, search: "")
        Task { [received] in
            while let answer = try? await read.next() {
                received.record("\(answer.asked)")
            }
        }
        try await Wait.until { handle.line.owed == 1 }
        handle.line.handOnNext()
        try await Wait.until {
            received.all == ["[]"] && handle.line.readersWaiting == 1
        }

        // The app counts no new first answer for a selection it names.
        try read.setSelected(selected: ["rel-row-1"])

        #expect(handle.line.firstAnswersAwaited == 0)
    }

    @Test("a release files read that moves waits for no first answer")
    func aMovedReleaseFilesReadAwaitsNoFirstAnswer() async throws {
        let handle = FakeAppHandle(albumRows: [])
        defer { handle.line.close() }
        let read = handle.albums().subscribeReleaseFiles()
        Task { [received] in
            while (try? await read.next()) != nil {
                received.record("files")
            }
        }
        try read.setRequest(request: Self.files(of: "rel-1"))
        try await Wait.until { handle.line.owed == 1 }
        handle.line.handOnNext()
        try await Wait.until {
            received.all == ["files"] && handle.line.readersWaiting == 1
        }

        // The app counts no new first answer for another release it names.
        try read.setRequest(request: Self.files(of: "rel-2"))

        #expect(handle.line.firstAnswersAwaited == 0)
    }

    private static func files(of releaseId: String)
        -> BridgeReleaseFilesRequest
    {
        BridgeReleaseFilesRequest(
            releaseId: releaseId,
            order: BridgeReleaseFileOrder(column: .name, descending: false)
        )
    }

    @Test("handing on everything owed hands on each answer in turn order")
    func handingOnEverythingOwed() async throws {
        call("b")
        try await Wait.until { line.calls.all.count == 1 }
        call("a")
        try await Wait.until { line.owed == 2 }

        #expect(line.handOnEverythingOwed() == 2)

        try await Wait.until { received.all.count == 2 }
        #expect(line.handOnEverythingOwed() == 0)
    }

    /// Starts a write whose change owes `read` a value, as a command that
    /// counts in the line, and hands its turn on. The write notes what it
    /// answers.
    private func writeValue(
        to read: PullQueue<String>,
        cancellable: Bool = false
    ) async throws -> Task<Void, Never> {
        let write = UnansweredCommand.task(counting: line.unanswered) {
            [line, received] in
            let change: @Sendable () -> String = {
                read.owe("new")
                return "saved"
            }
            do {
                received.record(
                    try await cancellable
                        ? line.cancellableWrite("rename", change: change)
                        : line.write("rename", change: change)
                )
            }
            catch {
                received.record("cancelled")
            }
        }
        try await Wait.until { line.calls.all.count == 1 }
        #expect(line.handOnNext())
        // The line owes the value from the moment the change queues it, so
        // this also waits for the write to leave its turn.
        try await Wait.until { line.owed == 1 && line.onTheirWay == 0 }
        return write
    }

    /// A read whose reader waits for a value.
    private func waitingRead() async throws -> PullQueue<String> {
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        pull(read)
        try await Wait.until { line.readersWaiting == 1 }
        return read
    }

    @Test("a write answers once its reader took the value it queued")
    func aWriteAnswersAfterItsReadIsTaken() async throws {
        let read = try await waitingRead()
        let write = try await writeValue(to: read)

        #expect(line.handOnNext())
        try await Wait.until { received.all == ["new"] }
        #expect(!line.handOnNext())
        #expect(line.unanswered.commandsRunning == 0)

        pull(read)
        try await Wait.until { line.owed == 1 }
        #expect(received.all == ["new"])
        #expect(line.handOnNext())
        await write.value
        #expect(received.all == ["new", "saved"])
        #expect(line.isSettled)
        read.cancel()
    }

    @Test("a write that queues no value answers in its turn")
    func aWriteThatQueuesNothingAnswersInItsTurn() async throws {
        let read = try await waitingRead()
        let write = Task { [line] in
            try await line.write("rename") { "saved" }
        }
        try await Wait.until { line.owed == 1 }

        #expect(line.handOnNext())
        #expect(try await write.value == "saved")
        #expect(line.isSettled)
        read.cancel()
    }

    @Test("a read that ends while a write waits for it lets the write answer")
    func aReadThatEndsLetsTheWriteAnswer() async throws {
        let read = try await waitingRead()
        let write = try await writeValue(to: read)

        read.cancel()
        try await Wait.until { line.owed == 1 }
        #expect(line.handOnNext())
        await write.value
        #expect(received.all == ["saved"])
        #expect(line.isSettled)
    }

    @Test("a held write waits for one release, then for its read")
    func aHeldWriteIsReleasedOnce() async throws {
        let read = try await waitingRead()
        line.hold(call: "rename")
        let write = Task { [line, received] in
            let answer = try await line.write("rename") {
                read.owe("new")
                return "saved"
            }
            received.record(answer)
        }
        try await Wait.until { line.calls.all.count == 1 }
        #expect(!line.handOnNext())

        #expect(line.handOnHeld(call: "rename"))
        try await Wait.until { line.owed == 1 && line.onTheirWay == 0 }
        #expect(!line.handOnHeld(call: "rename"))
        #expect(line.handOnNext())
        try await Wait.until { received.all == ["new"] }
        pull(read)
        try await Wait.until { line.owed == 1 }
        #expect(line.handOnNext())
        try await write.value
        #expect(received.all == ["new", "saved"])
        read.cancel()
    }

    @Test("closing the fake ends a waiting write")
    func closingEndsAWaitingWrite() async throws {
        let read = try await waitingRead()
        let write = try await writeValue(to: read)

        line.close()

        await write.value
        #expect(received.all == ["cancelled"])
        #expect(line.isSettled)
    }

    @Test("the app's cancel ends a write that waits for its read")
    func aCancelEndsAWaitingWrite() async throws {
        let read = try await waitingRead()
        let write = try await writeValue(to: read, cancellable: true)

        write.cancel()

        await write.value
        #expect(received.all == ["cancelled"])
        #expect(line.owed == 1)
        read.cancel()
    }

    @Test("the app's cancel ends a write made on the main actor, unmade")
    func aCancelEndsAWaitingMainActorWrite() async throws {
        let task = Task { [line, received] in
            try await line.cancellableWriteOnMainActor("delete", "one") {
                received.record("made")
            }
        }
        try await Wait.until { line.owed == 1 }

        task.cancel()

        await #expect(throws: CancellationError.self) { try await task.value }
        #expect(received.all.isEmpty)
        #expect(line.isSettled)
    }

    @Test("the app's cancel ends a call's wait to send")
    func aCancelEndsAWaitingSend() async throws {
        let task = Task { [line] in
            try await line.waitToSend("cast", "kitchen")
        }
        try await Wait.until { line.owed == 1 }

        task.cancel()

        await #expect(throws: CancellationError.self) { try await task.value }
        #expect(line.isSettled)
    }

    @Test("closing the fake cancels waiting and later calls")
    func closingCancelsWaitingAndLaterCalls() async throws {
        let waiting = Task {
            try await line.call("fetchLibraryImageBytes", "first-cover") {}
        }
        try await Wait.until { line.imagesOwed == 1 }
        #expect(
            line.calls.all == [
                RecordedCall("fetchLibraryImageBytes", "first-cover")
            ]
        )

        line.close()

        await #expect(throws: CancellationError.self) {
            try await line.call("fetchLibraryImageBytes", "late-cover") {}
        }
        await #expect(throws: CancellationError.self) {
            try await waiting.value
        }
        #expect(
            line.calls.all == [
                RecordedCall("fetchLibraryImageBytes", "first-cover"),
                RecordedCall("fetchLibraryImageBytes", "late-cover"),
            ]
        )
        #expect(line.isSettled)
    }

    @Test("closing the fake cancels a later read and names it to the test")
    func closingReportsALateRead() async {
        let reported = CallLog<String>()
        line.close { reported.record($0) }
        let read = PullQueue<String>(
            line: line,
            name: "lateCover",
            arguments: .nothing,
            owesFirstAnswer: true
        )

        #expect(reported.all.count == 1)
        #expect(reported.all.first?.contains("lateCover") == true)
        do {
            _ = try await read.next()
            Issue.record("The late read answered")
        }
        catch BridgeError.Cancelled {}
        catch { Issue.record(error) }
        do {
            try line.checkForFailure()
            Issue.record("The fake accepted a late read")
        }
        catch {
            #expect(String(describing: error).contains("lateCover"))
        }
    }
}
