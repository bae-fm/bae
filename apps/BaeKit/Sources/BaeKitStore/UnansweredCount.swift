import BaeKit

/// Reads, calls, fixture answers and unfinished app work in a debug build.
public final class UnansweredCount: Sendable {
    #if DEBUG
        private static let total = Recorded(0)
        private let count = Recorded(0)
        /// The commands among `count` (`UnansweredCommand`).
        private let commands = Recorded(0)
        private let pending = Recorded(0)
        private let includesInProcessTotal: Bool
    #endif

    /// A fake counts its reads separately from the rest of the app.
    public init(includesInProcessTotal: Bool = true) {
        #if DEBUG
            self.includesInProcessTotal = includesInProcessTotal
        #endif
    }

    #if DEBUG
        /// The things asked for and not yet handed back.
        public var value: Int { count.value }

        // periphery:ignore - the apps' test `Settled` reads it, which the
        // app scan does not see.
        /// Outstanding reads, images, library creates, commands, fixture
        /// answers and unfinished app work outside the fakes.
        public static var unanswered: Int { total.value }

        // periphery:ignore - the fake core's settle reads it, which the app
        // scan does not see.
        /// The commands that run in the app now, each also counted in
        /// `value`. A fake core's settle reads them apart from its reads: a
        /// read waits in the fake after its first answer, uncounted, so it
        /// cannot stand in for a command.
        public var commandsRunning: Int { commands.value }

        // periphery:ignore - the fake core's settle reads it, which the app
        // scan does not see.
        /// Work that keeps the app from settling while the fake can still
        /// deliver answers.
        public var pendingWork: Int { pending.value }

        public func change(by delta: Int) {
            guard delta != 0 else { return }
            count.change { $0 += delta }
            if includesInProcessTotal { Self.total.change { $0 += delta } }
        }

        /// A command starts or stops counting.
        fileprivate func changeCommands(by delta: Int) {
            commands.change { $0 += delta }
            change(by: delta)
        }
    #endif

    /// Count work separately from the reads and commands that gate delivery
    /// of fake answers.
    public func changePendingWork(by delta: Int) {
        #if DEBUG
            pending.change { $0 += delta }
            if includesInProcessTotal { Self.total.change { $0 += delta } }
        #endif
    }
}

/// A command the app sends core, such as a press's play or a change of an
/// open form, which runs after the press returns. In a debug build it counts
/// in the count its owner was given, from the press until it ends, except
/// while a call it made waits in a fake core for its answer, while it waits
/// its turn behind an earlier write (`SerialCommands`) and while it waits for
/// the person to answer what it shows them (`CastStart`), so that a test's
/// settle waits until the command ends or needs the test's next action. A
/// command that another command starts is part of that one: the two count
/// once, and not while a call of either waits in the fake, since the one that
/// waits for the other would keep the settle from handing on the answer both
/// need. Without a count, a command counts in the process's total.
public final class UnansweredCommand: Sendable {
    #if DEBUG
        // periphery:ignore - the fake core reads it, which the app scan does
        // not see.
        /// The command whose task, or a task that task started, runs now.
        @TaskLocal
        public static var current: UnansweredCommand?
        private let count: UnansweredCount
        /// What the command waits for, meanwhile not counting: calls it made
        /// that wait in a fake core, turns behind earlier writes, and the
        /// person's answers.
        private let waits = Recorded(0)
    #endif

    /// Runs `start` outside the command that runs now, so that a task it
    /// starts is no part of that command: a task that pulls for as long as a
    /// screen reads would keep the command counting until the screen closes.
    public static func apart<Value>(_ start: () -> Value) -> Value {
        #if DEBUG
            $current.withValue(nil, operation: start)
        #else
            start()
        #endif
    }

    /// A command that counts in `unanswered` from now until it is released,
    /// or the command that runs now, which the new one is part of.
    public static func pressed(
        counting unanswered: UnansweredCount?
    ) -> UnansweredCommand {
        #if DEBUG
            if let current { return current }
        #endif
        return UnansweredCommand(counting: unanswered)
    }

    private init(counting unanswered: UnansweredCount?) {
        #if DEBUG
            count = unanswered ?? UnansweredCount()
            count.changeCommands(by: 1)
        #endif
    }

    deinit {
        #if DEBUG
            if waits.value == 0 { count.changeCommands(by: -1) }
        #endif
    }

    /// Runs `command` on the main actor in a new task, and counts it in
    /// `unanswered` from now until it ends. The task's value is what
    /// `command` returns. The task reaches what `command` asks for before its
    /// first wait in the order such tasks were made.
    @discardableResult
    public static func task<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ command: sending @escaping @MainActor () async -> Value
    ) -> Task<Value, Never> {
        let sent = pressed(counting: unanswered)
        return Task { @MainActor in await sent.runOnMainActor(command) }
    }

    /// Runs `command` on the main actor in a new task, counts it in
    /// `unanswered` from now until it ends, and then runs `rest` in that task,
    /// uncounted, with how the command ended: for a command that a longer
    /// task goes on after, such as the read of a track's suggested name, which
    /// a save panel follows. `rest` starts in the turn of the main actor that
    /// ends the count, so a settle finds the command or what `rest` did before
    /// it first suspended. A cancel of the task reaches the command.
    @discardableResult
    public static func task<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ command: sending @escaping @MainActor () async throws -> Value,
        then rest:
            sending @escaping @MainActor (Result<Value, any Error>) async ->
            Void
    ) -> Task<Void, Never> {
        var sent: UnansweredCommand? = pressed(counting: unanswered)
        return Task { @MainActor in
            guard let ended = await sent?.ended(running: command) else {
                preconditionFailure("The command was released before it ran")
            }
            // Releasing the command ends its count. No await may come between
            // this and `rest`.
            sent = nil
            await rest(ended)
        }
    }

    /// Runs `command` as this command, and returns how it ended.
    @MainActor
    private func ended<Value: Sendable>(
        running command: @MainActor () async throws -> Value
    ) async -> Result<Value, any Error> {
        do {
            return .success(try await runOnMainActor(command))
        }
        catch {
            return .failure(error)
        }
    }

    // periphery:ignore:parameters isolation - it runs `command` on the
    // caller's actor, which the scan does not count as a use.
    /// Runs `command` in the current task, and counts it in `unanswered`
    /// until it ends.
    public static func run<Value>(
        counting unanswered: UnansweredCount?,
        isolation: isolated (any Actor)? = #isolation,
        _ command: () async throws -> Value
    ) async rethrows -> Value {
        try await pressed(counting: unanswered).run(command)
    }

    /// `run` of a command of the main actor. `run` takes a command of no
    /// actor, so a command passed to it goes to the global executor and back
    /// before it starts, and the commands of two tasks start in either order.
    @MainActor
    private func runOnMainActor<Value>(
        _ command: @MainActor () async throws -> Value
    ) async rethrows -> Value {
        #if DEBUG
            try await Self.$current.withValue(self) { try await command() }
        #else
            try await command()
        #endif
    }

    // periphery:ignore:parameters isolation - it runs `command` on the
    // caller's actor, which the scan does not count as a use.
    /// Runs `command` in the current task as this command, or as a part of
    /// it.
    public func run<Value>(
        isolation: isolated (any Actor)? = #isolation,
        _ command: () async throws -> Value
    ) async rethrows -> Value {
        #if DEBUG
            try await Self.$current.withValue(self) { try await command() }
        #else
            try await command()
        #endif
    }

    #if DEBUG
        // periphery:ignore - the fake core reads it, which the app scan does
        // not see.
        /// Whether the command counts in `count`.
        public func counts(in count: UnansweredCount) -> Bool {
            self.count === count
        }

        /// The command starts or stops waiting for what a settle must not
        /// wait out: the answer of a call that waits in a fake core, which the
        /// fake's own count covers, its turn behind an earlier write, which
        /// that write's command covers, or the person's answer, which only the
        /// test's next action gives. The command counts only while it waits
        /// for none of them.
        public func changeWaits(by delta: Int) {
            let (before, after) = waits.change { waits in
                defer { waits += delta }
                return (waits, waits + delta)
            }
            if before == 0, after > 0 { count.changeCommands(by: -1) }
            if before > 0, after == 0 { count.changeCommands(by: 1) }
        }
    #endif
}
