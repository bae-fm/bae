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
        let first = Task { @MainActor in await commands.allEnded(counting: nil)
        }
        let second = Task { @MainActor in await commands.allEnded(counting: nil)
        }
        // Both waits have taken their turn behind the command.
        await Task { @MainActor in }.value
        release.finish()
        await first.value
        await second.value
        #expect(!commands.hasUnended)
    }

    @Test("a cancelled wait does not wait for a command asked for later")
    func aCancelledWaitTakesNoFurtherTurn() async {
        let commands = SerialCommands()
        let (first, endFirst) = AsyncStream.makeStream(of: Void.self)
        let (second, endSecond) = AsyncStream.makeStream(of: Void.self)
        commands.enqueue(counting: nil) { for await _ in first {} }
        let wait = Task { @MainActor in await commands.allEnded(counting: nil) }
        // The wait has taken its turn behind the first command.
        await Task { @MainActor in }.value
        commands.enqueue(counting: nil) { for await _ in second {} }
        wait.cancel()
        endFirst.finish()
        await wait.value
        #expect(commands.hasUnended)
        endSecond.finish()
    }
}
