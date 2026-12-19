import BaeKit

/// Reads, calls or fixture answers that are still outstanding in a debug
/// build.
public final class UnansweredCount: Sendable {
    #if DEBUG
        private static let total = Recorded(0)
        private let count = Recorded(0)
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
        /// Outstanding reads, images, library creates, commands and fixture
        /// answers outside the fakes.
        public static var unanswered: Int { total.value }

        /// The commands the app sent that have yet to end
        /// (`UnansweredCommand`). A settle over a fake core reads them alone,
        /// since the app's reads wait in the fake.
        public static let commands = UnansweredCount()

        public func change(by delta: Int) {
            guard delta != 0 else { return }
            count.change { $0 += delta }
            if includesInProcessTotal { Self.total.change { $0 += delta } }
        }
    #endif
}

/// A command the app sends core, such as a press's play or a change of an
/// open form, which a task runs after the press returns. In a debug build it
/// counts in `UnansweredCount.commands` from its making until it goes, so
/// that a test's settle waits for the command to end.
public final class UnansweredCommand: Sendable {
    public init() {
        #if DEBUG
            UnansweredCount.commands.change(by: 1)
        #endif
    }

    deinit {
        #if DEBUG
            UnansweredCount.commands.change(by: -1)
        #endif
    }
}
