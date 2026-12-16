import BaeKitStore
import SwiftUI

extension View {
    /// `task(id:_:)` for a task that opens a read. A debug build counts the
    /// read from the body that schedules it, each time `id` changes, until
    /// the task starts, so a test that waits for the app to settle also waits
    /// through the turns between the body and the task. A body with `reads`
    /// false counts nothing, for an id whose task opens no read.
    public func readTask<ID: Equatable>(
        id: ID,
        reads: Bool = true,
        _ action: @escaping @MainActor @Sendable () async -> Void
    ) -> some View {
        #if DEBUG
            modifier(ScheduledReadTask(id: id, reads: reads, action: action))
        #else
            task(id: id) { await action() }
        #endif
    }

    /// `task(id:_:)` for a view that SwiftUI may build without showing, such
    /// as a lazy row or a navigation destination. A debug build counts from
    /// the view's appearance until its task starts.
    public func readTaskOnAppearance<ID: Equatable>(
        id: ID,
        _ action: @escaping @MainActor @Sendable () async -> Void
    ) -> some View {
        #if DEBUG
            modifier(ScheduledReadOnAppearance(id: id, action: action))
        #else
            task(id: id) { await action() }
        #endif
    }

    /// `task(_:)` for a task that opens a read, started once as the view
    /// appears (`readTask(id:_:)`).
    public func readTask(
        _ action: @escaping @MainActor @Sendable () async -> Void
    ) -> some View {
        readTask(id: ReadsOnce(), action)
    }
}

extension View {
    /// `onAppear(perform:)` for an action that opens a read. A debug build
    /// counts the read from the body that first shows the view until the
    /// action runs (`readTask(id:_:)`).
    public func readOnAppear(_ action: @escaping @MainActor () -> Void)
        -> some View
    {
        #if DEBUG
            modifier(ScheduledReadAppear(action: action))
        #else
            onAppear(perform: action)
        #endif
    }

    /// `onChange(of:_:)` for an action that opens a read, which runs each
    /// time `value` changes. A debug build counts the read from the body
    /// that sees the change until the action runs.
    public func readOnChange<Value: Equatable>(
        of value: Value,
        _ action: @escaping @MainActor () -> Void
    ) -> some View {
        readOnChange(of: value, initial: false) { _, _ in action() }
    }

    /// `onChange(of:initial:_:)` for an action that opens a read, which gets
    /// the old and the new value, and with `initial` also runs as the view
    /// appears. A debug build counts the read as `readOnChange(of:_:)` does,
    /// and from the first body when `initial` is set.
    public func readOnChange<Value: Equatable>(
        of value: Value,
        initial: Bool,
        _ action: @escaping @MainActor (Value, Value) -> Void
    ) -> some View {
        #if DEBUG
            modifier(
                ScheduledReadChange(
                    value: value,
                    initial: initial,
                    action: action
                )
            )
        #else
            onChange(of: value, initial: initial, action)
        #endif
    }
}

/// The identity of a read the view opens once.
private struct ReadsOnce: Equatable, Sendable {}

#if DEBUG
    private struct ScheduledReadTask<ID: Equatable>: ViewModifier {
        let id: ID
        let reads: Bool
        let action: @MainActor @Sendable () async -> Void

        @State
        private var scheduling = Scheduling<ID>()

        func body(content: Content) -> some View {
            // The scheduling is a reference that holds no state SwiftUI
            // reads, so the body changes it without a new run.
            scheduling.schedule(id, reads: reads)
            return content.task(id: id) { [scheduling, id] in
                scheduling.started(id)
                await action()
            }
        }
    }

    private struct ScheduledReadOnAppearance<ID: Equatable>: ViewModifier {
        let id: ID
        let action: @MainActor @Sendable () async -> Void

        @State
        private var scheduling = Scheduling<ID>()

        func body(content: Content) -> some View {
            content
                // Runs as the view appears, and each time `id` changes while
                // it shows.
                .onChange(of: id, initial: true) { [scheduling] _, new in
                    scheduling.schedule(new)
                }
                .task(id: id) { [scheduling, id] in
                    scheduling.started(id)
                    await action()
                }
        }
    }

    private struct ScheduledReadAppear: ViewModifier {
        let action: @MainActor () -> Void

        @State
        private var scheduling = Scheduling<ReadsOnce>()

        func body(content: Content) -> some View {
            scheduling.schedule(ReadsOnce())
            return content.onAppear { [scheduling] in
                scheduling.started(ReadsOnce())
                action()
            }
        }
    }

    private struct ScheduledReadChange<Value: Equatable>: ViewModifier {
        let value: Value
        let initial: Bool
        let action: @MainActor (Value, Value) -> Void

        @State
        private var scheduling = Scheduling<Value>()

        func body(content: Content) -> some View {
            // `onChange` runs no action for the first value unless `initial`.
            scheduling.schedule(value, counts: initial)
            return content.onChange(of: value, initial: initial) {
                [scheduling] old, new in
                scheduling.started(new)
                action(old, new)
            }
        }
    }

    /// The id the view's last task or action ran for, and the wait of the
    /// read its latest body scheduled, which counts as a read owed its first
    /// answer from that body until the task or action starts. A body whose
    /// id is back at the one that last ran schedules nothing: SwiftUI starts
    /// no task or action for it.
    private final class Scheduling<ID: Equatable>: @unchecked Sendable {
        private struct Ran {
            let id: ID
        }

        private let lock = NSLock()
        private var ran: Ran?
        private var waiting: ScreenReads.FirstValue?

        /// A body with `id`: a read is scheduled when the task or action
        /// last ran for another id, unless `counts` is false, which records
        /// `id` as the one that ran.
        func schedule(_ id: ID, counts: Bool = true, reads: Bool = true) {
            lock.lock()
            defer { lock.unlock() }
            guard reads else {
                waiting?.answered()
                waiting = nil
                return
            }
            if !counts, ran == nil {
                ran = Ran(id: id)
            }
            if ran?.id == id {
                waiting?.answered()
                waiting = nil
            }
            else if waiting == nil {
                waiting = ScreenReads.scheduled()
            }
        }

        /// The task or action started for `id`.
        func started(_ id: ID) {
            lock.lock()
            defer { lock.unlock() }
            ran = Ran(id: id)
            waiting?.answered()
            waiting = nil
        }
    }
#endif
