import BaeKitConcurrency
import BaeKitStore

/// A `SerialCommands` for each thing that commands write, so that those for one
/// thing are sent one at a time, in the order the person asked for them, while
/// those for other things go on meanwhile.
@MainActor
public final class KeyedSerialCommands<Key: Hashable> {
    private var commands: [Key: SerialCommands] = [:]

    public nonisolated init() {}

    /// The commands that write `key`.
    public subscript(key: Key) -> SerialCommands {
        if let existing = commands[key] { return existing }
        let new = SerialCommands()
        commands[key] = new
        return new
    }

    /// `SerialCommands.press` of each of `keys`: a change made to them, which
    /// takes its turns only later.
    public func press(
        over keys: some Collection<Key>
    ) -> @MainActor @Sendable () -> Void {
        let ends = keys.map { self[$0].press() }
        return { for end in ends { end() } }
    }

    /// Runs `work`, one call that writes each of `keys`, as a command of each
    /// of them: it starts once their commands asked for before this call have
    /// ended, and those asked for after it wait until it ends. Each key that
    /// `work` answers with counts a failure. A cancel of the caller cancels
    /// the work, and work that has not started then does not run.
    public func perform(
        over keys: some Collection<Key>,
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async -> Set<Key>
    ) async where Key: Sendable {
        // A turn of each key that ends once those asked for before have.
        let earlier = keys.map {
            self[$0].enqueue(counting: unanswered) {}
        }
        #if DEBUG
            let caller = UnansweredCommand.current
            // What the turns below wait in: the call ends their waits itself,
            // so that their commands count again before it has ended.
            let turns = Waiting()
            var workEnded = false
        #endif
        let call = Task { () -> Set<Key> in
            #if DEBUG
                defer {
                    workEnded = true
                    turns.releaseAll()
                }
            #endif
            for turn in earlier { await turn.value }
            guard !Task.isCancelled else { return [] }
            return await work()
        }
        // Taken before anything else runs, so that no command comes between
        // a key's two turns.
        for key in keys {
            // Outside the caller's command, which runs the work that each of
            // these turns waits for: a turn of another command waits for the
            // caller's, not the caller's for the turn.
            UnansweredCommand.apart {
                _ = self[key]
                    .enqueue(counting: unanswered, refusal: true) {
                        #if DEBUG
                            // A turn that runs as the caller's command goes
                            // on counting: the work is part of that command.
                            if UnansweredCommand.current !== caller {
                                await turns.wait(unless: workEnded)
                            }
                        #endif
                        return await call.value.contains(key)
                    }
            }
        }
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

    /// Whether a command of one of `keys` has not ended, a pressed one
    /// included.
    public func hasUnended(of keys: some Sequence<Key>) -> Bool {
        keys.contains { commands[$0]?.hasUnended == true }
    }

    /// Returns once no command of `keys` is left that has not ended, those
    /// pressed or asked for while this waits included, or once the calling
    /// task is cancelled.
    public func allEnded(of keys: some Sequence<Key>) async {
        while hasUnended(of: keys), !Task.isCancelled {
            for key in keys { await commands[key]?.allEnded() }
        }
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
        await earlierEnded(of: keys, counting: unanswered).value
    }

    /// A task that ends once the commands of `keys` asked for before this
    /// call have ended. Its turns are taken at this call, so no command asked
    /// for later is among those it waits for.
    public func earlierEnded(
        of keys: some Sequence<Key>,
        counting unanswered: UnansweredCount?
    ) -> Task<Void, Never> {
        let turns = keys.compactMap {
            commands[$0]?.turn(counting: unanswered) {}
        }
        return Task { @MainActor in
            for turn in turns { await turn.value }
        }
    }

    /// A task that ends once the commands of `keys` asked for before it starts
    /// have ended, and answers the keys of which one of those failed after
    /// this call. A failure of a command asked for later is not among them.
    public func newFailures(
        of keys: Set<Key>,
        counting unanswered: UnansweredCount?
    ) -> Task<Set<Key>, Never> where Key: Sendable {
        let before = keys.map { ($0, failures(of: [$0])) }
        return Task { @MainActor in
            let turns = before.compactMap { key, failed in
                self.commands[key]
                    .map { commands in
                        commands.turn(counting: unanswered) {
                            commands.failures == failed ? nil : key
                        }
                    }
            }
            var failedSince: Set<Key> = []
            for turn in turns {
                if let key = await turn.value { failedSince.insert(key) }
            }
            return failedSince
        }
    }
}

/// Commands sent one at a time, in the order the person asked for them. A
/// command has not ended from its press, or from the call that asks for its
/// turn when nothing recorded a press. A command that waits its turn is part of
/// the one before it: the two count once (`UnansweredCommand`), from the first
/// press until the last command ends, and not while a call of either waits in a
/// fake core, since the later one can do nothing until that answer comes. So a
/// command that asks for work here from a task it counts in stops counting on
/// its own until that work ends.
@MainActor
public final class SerialCommands {
    private let tasks = SerialTasks()
    /// What the commands that have not ended count as.
    private weak var command: UnansweredCommand?
    /// How many calls of `perform` have failed and calls with a `refusal`
    /// have answered it, so that what waits for the commands before it can
    /// tell whether one of them did.
    public private(set) var failures = 0
    /// How many presses and commands asked for have not ended. A change that
    /// was pressed counts twice once it asks for its turn.
    private var unended = 0
    /// The waits for `unended` to reach zero.
    private let waiting = Waiting()

    public nonisolated init() {}

    /// Whether a command pressed or asked for has not ended.
    public var hasUnended: Bool { unended > 0 }

    /// Counts a change the person made as a command that has not ended, from
    /// this call until the returned closure is called: a change that takes its
    /// turn only after work of its own.
    public func press() -> @MainActor @Sendable () -> Void {
        unended += 1
        return { self.commandEnded() }
    }

    /// Returns once no command is left that has not ended, those pressed or
    /// asked for while this waits included, or once the calling task is
    /// cancelled. Takes no turn.
    public func allEnded() async {
        while hasUnended, !Task.isCancelled {
            await waiting.wait(unless: !hasUnended)
        }
    }

    private func commandEnded() {
        unended -= 1
        if unended == 0 { waiting.releaseAll() }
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
            self.commandEnded()
            return value
        }
    }

    /// Run `work` in a turn of its own behind the commands asked for before,
    /// as `enqueue` does, but not as a command that has not ended: what waits
    /// for the commands asked for before a call takes such turns, so one wait
    /// never waits for another's.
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
