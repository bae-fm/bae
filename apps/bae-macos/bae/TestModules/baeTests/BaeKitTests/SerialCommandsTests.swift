import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

@testable import baeTestSupport

/// The waits for a queue of commands that write one thing.
@MainActor
@Suite("SerialCommands")
struct SerialCommandsTests {
    @Test("two waits for an empty queue end once its command has ended")
    func twoWaitsForAnEmptyQueueEnd() async {
        let commands = SerialCommands()
        let (released, release) = AsyncStream.makeStream(of: Void.self)
        commands.enqueue(counting: nil) { for await _ in released {} }
        let first = Task { @MainActor in await commands.allEnded() }
        let second = Task { @MainActor in await commands.allEnded() }
        // Both waits have started.
        await Task { @MainActor in }.value
        release.finish()
        await first.value
        await second.value
        #expect(!commands.hasUnended)
    }

    @Test("a cancelled wait does not wait for a command asked for later")
    func aCancelledWaitDoesNotWaitForALaterCommand() async {
        let commands = SerialCommands()
        let (first, endFirst) = AsyncStream.makeStream(of: Void.self)
        let (second, endSecond) = AsyncStream.makeStream(of: Void.self)
        commands.enqueue(counting: nil) { for await _ in first {} }
        let wait = Task { @MainActor in await commands.allEnded() }
        // The wait has started.
        await Task { @MainActor in }.value
        commands.enqueue(counting: nil) { for await _ in second {} }
        wait.cancel()
        endFirst.finish()
        await wait.value
        #expect(commands.hasUnended)
        endSecond.finish()
    }

    @Test("a wait lasts while a pressed command has taken no turn")
    func aWaitLastsForAPressedCommand() async {
        let commands = SerialCommands()
        let ended = commands.press()
        var waited = false
        let wait = Task { @MainActor in
            await commands.allEnded()
            waited = true
        }
        // The wait has started.
        await Task { @MainActor in }.value
        #expect(!waited)
        ended()
        await wait.value
        #expect(!commands.hasUnended)
    }

    @Test("a cancelled wait ends while the pressed command goes on")
    func aCancelledWaitEnds() async {
        let commands = SerialCommands()
        let ended = commands.press()
        let wait = Task { @MainActor in await commands.allEnded() }
        // The wait has started.
        await Task { @MainActor in }.value
        wait.cancel()
        await wait.value
        #expect(commands.hasUnended)
        ended()
    }

    /// A test's wait finds the app settled when no command counts, so a command
    /// that waits for the queue's end counts again before the queue's last
    /// command stops counting.
    @Test("a command that waits for another's end counts before it goes on")
    func aWaitingCommandCountsBeforeItGoesOn() async {
        let count = UnansweredCount()
        let commands = SerialCommands()
        let (released, release) = AsyncStream.makeStream(of: Void.self)
        commands.enqueue(counting: count) { for await _ in released {} }
        let steps = CallLog<String>()
        let wait = UnansweredCommand.task(counting: count) {
            await commands.allEnded()
            steps.record("went on")
        }
        // The wait has started, and only the queue's command counts.
        await Task { @MainActor in }.value
        #expect(count.commandsRunning == 1)
        let countsBeforeItWentOn = CallLog<Int>()
        count.afterEachChangeOfCommands {
            if steps.all.isEmpty {
                countsBeforeItWentOn.record(count.commandsRunning)
            }
        }

        release.finish()
        await wait.value

        // The waiting command counts, and then the queue's command ends.
        #expect(countsBeforeItWentOn.all == [2, 1])
    }
}
