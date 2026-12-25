import BaeKitConcurrency
import BaeKitStore

/// A `SerialCommands` for each thing that commands write, so that those for one
/// thing are sent one at a time, in the order the person asked for them, while
/// those for other things go on meanwhile.
@MainActor
public final class KeyedSerialCommands<Key: Hashable> {
    private var commands: [Key: SerialCommands] = [:]
    /// The expected commands that have yet to take their turns.
    private var expected: [ExpectedCommand: Expected] = [:]
    /// How many commands have been expected, which names each one.
    private var expectations = 0

    /// A command recorded by `expect` before it takes its turns.
    public struct ExpectedCommand: Hashable, Sendable {
        fileprivate let number: Int
    }

    private struct Expected {
        let keys: Set<Key>
        /// The waits for the command to take its turns.
        var waits: [CheckedContinuation<Void, Never>] = []
    }

    public nonisolated init() {}

    /// The commands that write `key`.
    public subscript(key: Key) -> SerialCommands {
        if let existing = commands[key] { return existing }
        let new = SerialCommands()
        commands[key] = new
        return new
    }

    /// Records a command that writes `keys` and takes its turns only after
    /// work of its own, such as sending a field's text first: from this call
    /// on, the keys have a command that has not ended. `perform` takes the
    /// turns of a command passed to it. A command that takes none is passed
    /// to `withdraw`.
    public func expect(over keys: Set<Key>) -> ExpectedCommand {
        expectations += 1
        let command = ExpectedCommand(number: expectations)
        expected[command] = Expected(keys: keys)
        return command
    }

    /// Stop expecting `command`. A command that took its turns, or was
    /// withdrawn before, is expected no longer.
    public func withdraw(_ command: ExpectedCommand) {
        for wait in expected.removeValue(forKey: command)?.waits ?? [] {
            wait.resume()
        }
    }

    /// Runs `work`, one call that writes each of `keys`, as a command of each
    /// of them: it starts once their commands asked for before this call have
    /// ended, and those asked for after it wait until it ends. Each key that
    /// `work` answers with counts a failure. A cancel of the caller cancels
    /// the work, and work that has not started then does not run. `command`
    /// is the one `expect` recorded for this call, if it did.
    public func perform(
        over keys: some Collection<Key>,
        as command: ExpectedCommand? = nil,
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async -> Set<Key>
    ) async where Key: Sendable {
        // A turn of each key that ends once those asked for before have.
        let earlier = keys.map {
            self[$0].enqueue(counting: unanswered) {}
        }
        let call = Task { () -> Set<Key> in
            for turn in earlier { await turn.value }
            guard !Task.isCancelled else { return [] }
            return await work()
        }
        // Taken before anything else runs, so that no command comes between
        // a key's two turns.
        for key in keys {
            _ = self[key]
                .enqueue(counting: unanswered, refusal: true) {
                    await call.value.contains(key)
                }
        }
        if let command { withdraw(command) }
        await withTaskCancellationHandler {
            _ = await call.value
        } onCancel: {
            call.cancel()
        }
    }

    /// How many of the calls of `perform` have failed, over the keys of
    /// `keys`.
    public func failures(of keys: some Sequence<Key>) -> Int {
        keys.reduce(0) { $0 + (commands[$1]?.failures ?? 0) }
    }

    /// Whether a command of one of `keys` has not ended, an expected one
    /// included.
    public func hasUnended(of keys: some Sequence<Key>) -> Bool {
        keys.contains { commands[$0]?.hasUnended == true }
            || expectedCommand(of: keys) != nil
    }

    /// Returns once no command of `keys` is left that has not ended, those
    /// asked for or expected while this waits included, or once the calling
    /// task is cancelled and the turn it waits for has come.
    public func allEnded(
        of keys: some Sequence<Key>,
        counting unanswered: UnansweredCount?
    ) async {
        while hasUnended(of: keys), !Task.isCancelled {
            while let command = expectedCommand(of: keys) {
                await withCheckedContinuation {
                    expected[command]?.waits.append($0)
                }
            }
            for key in keys {
                await commands[key]?.allEnded(counting: unanswered)
            }
        }
    }

    /// An expected command of one of `keys`, if there is one.
    private func expectedCommand(
        of keys: some Sequence<Key>
    ) -> ExpectedCommand? {
        guard !expected.isEmpty else { return nil }
        let keys = Set(keys)
        return expected.first { !$0.value.keys.isDisjoint(with: keys) }?.key
    }

    /// Returns once the commands asked for before this call have ended, those
    /// of every key.
    public func ended(counting unanswered: UnansweredCount?) async {
        await ended(of: commands.keys, counting: unanswered)
    }

    /// Returns once the commands of `keys` asked for before this call have
    /// ended.
    public func ended(
        of keys: some Sequence<Key>,
        counting unanswered: UnansweredCount?
    ) async {
        let turns = keys.compactMap {
            commands[$0]?.turn(counting: unanswered) {}
        }
        for turn in turns { await turn.value }
    }
}

/// Commands sent one at a time, in the order the person asked for them. A
/// command that waits its turn is part of the one before it: the two count
/// once, from the first press until the last command ends, and not while a call
/// of either waits in a fake core, since the later one can do nothing until
/// that answer comes. So a command that asks for work here from a task it
/// counts in stops counting on its own until that work ends.
@MainActor
public final class SerialCommands {
    private let tasks = SerialTasks()
    /// What the commands that have not ended count as.
    private weak var command: UnansweredCommand?
    /// How many calls of `perform` have failed and calls with a `refusal`
    /// have answered it, so that what waits for the commands before it can
    /// tell whether one of them did.
    public private(set) var failures = 0
    /// How many commands asked for have not ended.
    private var unended = 0

    public nonisolated init() {}

    /// Whether a command asked for has not ended.
    public var hasUnended: Bool { unended > 0 }

    /// Returns once no command is left that has not ended, those asked for
    /// while this waits included: it takes a turn again until no command is
    /// behind its own. A cancel of the caller keeps it from taking another.
    public func allEnded(counting unanswered: UnansweredCount?) async {
        while hasUnended, !Task.isCancelled {
            await turn(counting: unanswered) {}.value
        }
    }

    /// `enqueue` of work that may fail: returns once `work` has ended with
    /// what it returned, or throws what it threw.
    public func perform<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async throws -> Value
    ) async throws -> Value {
        try await enqueue(counting: unanswered) {
            () async -> Result<Value, any Error> in
            do { return .success(try await work()) }
            catch {
                self.failures += 1
                return .failure(error)
            }
        }
        .value.get()
    }

    /// `perform` of work that core may refuse without throwing: it answers
    /// `refusal` then. A cancel of the caller cancels the work, which then
    /// does not count as failed.
    public func perform<Value: Sendable & Equatable>(
        counting unanswered: UnansweredCount?,
        refusal: Value,
        _ work: @escaping @MainActor () async throws -> Value
    ) async throws -> Value {
        let command = enqueue(counting: unanswered) {
            () async -> Result<Value, any Error> in
            do {
                try Task.checkCancellation()
                let value = try await work()
                if value == refusal, !Task.isCancelled { self.failures += 1 }
                return .success(value)
            }
            catch {
                if !Task.isCancelled { self.failures += 1 }
                return .failure(error)
            }
        }
        return try await withTaskCancellationHandler {
            await command.value
        } onCancel: {
            command.cancel()
        }
        .get()
    }

    /// `enqueue` of work that answers `refusal` when core refuses it, which
    /// counts as a failure. Work the caller cancelled does not count as
    /// failed.
    public func enqueue<Value: Sendable & Equatable>(
        counting unanswered: UnansweredCount?,
        refusal: Value,
        _ work: @escaping @MainActor () async -> Value
    ) -> Task<Value, Never> {
        enqueue(counting: unanswered) { () -> Value in
            let value = await work()
            if value == refusal, !Task.isCancelled { self.failures += 1 }
            return value
        }
    }

    /// Run `work` after the work asked for before it has ended, counting it in
    /// `unanswered` from now.
    @discardableResult
    public func enqueue<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async -> Value
    ) -> Task<Value, Never> {
        unended += 1
        return turn(counting: unanswered) {
            let value = await work()
            self.unended -= 1
            return value
        }
    }

    /// Run `work` in a turn of its own behind the commands asked for before,
    /// as `enqueue` does, but not as a command that has not ended: what waits
    /// for the commands takes such turns, so one wait never waits for
    /// another's.
    fileprivate func turn<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async -> Value
    ) -> Task<Value, Never> {
        let command = command ?? .pressed(counting: unanswered)
        self.command = command
        #if DEBUG
            // The command that asks, when it is another one, waits for the
            // turn, which `command` counts.
            let asking =
                UnansweredCommand.current === command
                ? nil : UnansweredCommand.current
            asking?.changeWaits(by: 1)
        #endif
        return tasks.enqueue {
            let value = await command.run(work)
            #if DEBUG
                asking?.changeWaits(by: -1)
            #endif
            return value
        }
    }
}
