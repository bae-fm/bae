import BaeKit
import os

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
/// while a call it made waits in a fake core for its answer, so that a test's
/// settle waits for the command to end. A command that another command starts
/// is part of that one: the two count once, and not while a call of either
/// waits in the fake, since the one that waits for the other would keep the
/// settle from handing on the answer both need. Without a count, a command
/// counts in the process's total.
public final class UnansweredCommand: Sendable {
    #if DEBUG
        // periphery:ignore - the fake core reads it, which the app scan does
        // not see.
        /// The command whose task, or a task that task started, runs now.
        @TaskLocal
        public static var current: UnansweredCommand?
        private let count: UnansweredCount
        /// The calls the command made that wait in a fake core.
        private let callsInFake = Recorded(0)
    #endif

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
            if callsInFake.value == 0 { count.changeCommands(by: -1) }
        #endif
    }

    /// Runs `command` on the main actor in a new task, and counts it in
    /// `unanswered` from now until it ends.
    @discardableResult
    public static func task(
        counting unanswered: UnansweredCount?,
        _ command: sending @escaping @MainActor () async -> Void
    ) -> Task<Void, Never> {
        let sent = pressed(counting: unanswered)
        return Task { @MainActor in await sent.run(command) }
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
        // periphery:ignore - the fake core calls it, which the app scan does
        // not see.
        /// A call the command made starts or stops waiting in a fake core for
        /// its answer: the command counts only while none waits, since the
        /// fake's own count covers the call.
        public func changeCallsInFake(by delta: Int) {
            let (before, after) = callsInFake.change { calls in
                defer { calls += delta }
                return (calls, calls + delta)
            }
            if before == 0, after > 0 { count.changeCommands(by: -1) }
            if before > 0, after == 0 { count.changeCommands(by: 1) }
        }
    #endif
}

/// A command that a press asks for and that is one part of a longer task, such
/// as the start of a pairing that the task then follows. It counts as an
/// `UnansweredCommand` from its making until `run` ends, while the task goes on.
public final class PressedCommand: Sendable {
    /// The command until `run` takes it.
    private let waiting: OSAllocatedUnfairLock<UnansweredCommand?>

    /// A command that counts in `unanswered` from now.
    public init(counting unanswered: UnansweredCount?) {
        waiting = OSAllocatedUnfairLock(
            initialState: .pressed(counting: unanswered)
        )
    }

    // periphery:ignore:parameters isolation - it runs `command` on the
    // caller's actor, which the scan does not count as a use.
    /// Runs `command` in the current task, and counts it until it ends. A
    /// command runs once.
    public func run<Value>(
        isolation: isolated (any Actor)? = #isolation,
        _ command: () async throws -> Value
    ) async rethrows -> Value {
        let taken = waiting.withLock { waiting in
            defer { waiting = nil }
            return waiting
        }
        guard let taken else { preconditionFailure("the command already ran") }
        return try await taken.run(command)
    }
}
