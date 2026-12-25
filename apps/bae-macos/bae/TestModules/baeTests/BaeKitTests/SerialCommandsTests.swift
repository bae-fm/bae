import BaeKitServices
import Testing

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
}
