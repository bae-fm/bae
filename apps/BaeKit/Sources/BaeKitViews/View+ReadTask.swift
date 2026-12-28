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
            modifier(UncoveredTask(id: id, action: action))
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
            modifier(UncoveredTask(id: id, action: action))
        #endif
    }

    /// `task(_:)` for a task that opens a read, started once as the view
    /// appears (`readTask(id:_:)`).
    public func readTask(
        _ action: @escaping @MainActor @Sendable () async -> Void
    ) -> some View {
        readTask(id: ReadsOnce(), action)
    }

    /// Counts a finite task through its last result, including calls that
    /// have yet to reach the fake and work that consumes their answers.
    public func readTaskUntilComplete(
        _ action: @escaping @MainActor @Sendable () async -> Void
    ) -> some View {
        readTaskUntilComplete(id: ReadsOnce(), action)
    }

    /// `readTaskUntilComplete(_:)` for a finite task that runs again when
    /// `id` changes, with `reads` as `readTask(id:reads:_:)` takes it.
    public func readTaskUntilComplete<ID: Equatable>(
        id: ID,
        reads: Bool = true,
        _ action: @escaping @MainActor @Sendable () async -> Void
    ) -> some View {
        #if DEBUG
            modifier(
                ScheduledReadTask(
                    id: id,
                    reads: reads,
                    countsCompletion: true,
                    action: action
                )
            )
        #else
            modifier(UncoveredTask(id: id, action: action))
        #endif
    }

    /// Runs `action` each time a full-screen cover covers the view
    /// (`ScreenCovers`), for a view whose reads stay open after its read
    /// task ends, which the action stops. Its read tasks start again when
    /// the cover closes.
    public func onCovered(_ action: @escaping @MainActor () -> Void)
        -> some View
    {
        modifier(OnCovered(action: action))
    }
}

/// Runs `action` each time a full-screen cover covers the view.
private struct OnCovered: ViewModifier {
    let action: @MainActor () -> Void

    @Environment(\.coverPlace)
    private var place

    func body(content: Content) -> some View {
        content.onChange(of: place.isCovered) { _, covered in
            if covered { action() }
        }
    }
}

/// A read task's id while the view is covered or not: a task for a covered
/// view starts nothing, and the view's uncovering starts it again.
private struct Uncovered<ID: Equatable>: Equatable {
    let id: ID
    let isCovered: Bool
}

#if !DEBUG
    private struct UncoveredTask<ID: Equatable>: ViewModifier {
        let id: ID
        let action: @MainActor @Sendable () async -> Void

        @Environment(\.coverPlace)
        private var place

        func body(content: Content) -> some View {
            let isCovered = place.isCovered
            return content.task(id: Uncovered(id: id, isCovered: isCovered)) {
                [isCovered] in
                if !isCovered { await action() }
            }
        }
    }
#endif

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
        var countsCompletion = false
        let action: @MainActor @Sendable () async -> Void

        @State
        private var scheduling = Scheduling<Uncovered<ID>>()
        @Environment(\.windowPendingWork)
        private var work
        @Environment(\.coverPlace)
        private var place

        func body(content: Content) -> some View {
            let isCovered = place.isCovered
            // The scheduling is a reference that holds no state SwiftUI
            // reads, so the body changes it without a new run. A covered
            // view's task opens no read.
            let shown = Uncovered(id: id, isCovered: isCovered)
            scheduling.schedule(shown, in: work, reads: reads && !isCovered)
            return content.runReadTask(
                id: shown,
                scheduling: scheduling,
                in: work,
                countsCompletion: countsCompletion,
                action: action
            )
        }
    }

    private struct ScheduledReadOnAppearance<ID: Equatable>: ViewModifier {
        let id: ID
        let action: @MainActor @Sendable () async -> Void

        @State
        private var scheduling = Scheduling<Uncovered<ID>>()
        @Environment(\.windowPendingWork)
        private var work
        @Environment(\.coverPlace)
        private var place

        func body(content: Content) -> some View {
            let isCovered = place.isCovered
            // A covered view's task opens no read.
            let shown = Uncovered(id: id, isCovered: isCovered)
            return
                content
                .onAppear {
                    scheduling.appeared(shown, in: isCovered ? nil : work)
                }
                .onChange(of: shown) { _, new in
                    scheduling.changedWhileAppeared(
                        new,
                        in: new.isCovered ? nil : work
                    )
                }
                .runReadTask(
                    id: shown,
                    scheduling: scheduling,
                    in: work,
                    action: action
                )
        }
    }

    extension View {
        fileprivate func runReadTask<ID: Equatable>(
            id: Uncovered<ID>,
            scheduling: Scheduling<Uncovered<ID>>,
            in work: WindowPendingWork?,
            countsCompletion: Bool = false,
            action: @escaping @MainActor @Sendable () async -> Void
        ) -> some View {
            task(id: id) { @MainActor in
                guard !Task.isCancelled, work?.acceptsReads != false else {
                    return
                }
                // A covered view's task opens no read. Its id counts as the
                // one that ran, so the uncovered body schedules the next read.
                if id.isCovered {
                    scheduling.started(id)
                    return
                }
                let completion =
                    countsCompletion ? work?.begin(.unfinishedAction) : nil
                defer { withExtendedLifetime(completion) {} }
                scheduling.started(id)
                await action()
            }
            .onDisappear { scheduling.left() }
        }
    }

    private struct ScheduledReadAppear: ViewModifier {
        let action: @MainActor () -> Void

        @State
        private var scheduling = Scheduling<ReadsOnce>()
        @Environment(\.windowPendingWork)
        private var work

        func body(content: Content) -> some View {
            scheduling.schedule(ReadsOnce(), in: work)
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
        @Environment(\.windowPendingWork)
        private var work

        func body(content: Content) -> some View {
            // `onChange` runs no action for the first value unless `initial`.
            scheduling.schedule(value, in: work, counts: initial)
            return content.onChange(of: value, initial: initial) {
                [scheduling] old, new in
                scheduling.started(new)
                action(old, new)
            }
        }
    }

    /// The id the view's last task or action ran for, and the wait of the
    /// read its latest body scheduled, which counts until the task or action
    /// starts. A body whose
    /// id is back at the one that last ran schedules nothing: SwiftUI starts
    /// no task or action for it.
    private final class Scheduling<ID: Equatable>: @unchecked Sendable {
        private struct Ran {
            let id: ID
        }

        private struct Waiting {
            let id: ID
            let token: WindowPendingWork.Token
        }

        private struct Appearance {
            var ran: Ran?
            var waiting: Waiting?
            var isVisible = false
        }

        private let lock = NSLock()
        private var appearance = Appearance()

        /// A body with `id`: a read is scheduled when the task or action
        /// last ran for another id, unless `counts` is false, which records
        /// `id` as the one that ran.
        func schedule(
            _ id: ID,
            in work: WindowPendingWork?,
            counts: Bool = true,
            reads: Bool = true
        ) {
            lock.withLock {
                if !counts, appearance.ran == nil {
                    appearance.ran = Ran(id: id)
                }
                update(id, in: reads ? work : nil)
            }
        }

        func appeared(_ id: ID, in work: WindowPendingWork?) {
            lock.withLock {
                appearance.isVisible = true
                update(id, in: work)
            }
        }

        func changedWhileAppeared(_ id: ID, in work: WindowPendingWork?) {
            lock.withLock {
                if appearance.isVisible { update(id, in: work) }
            }
        }

        func left() {
            lock.withLock {
                appearance = Appearance()
            }
        }

        private func update(_ id: ID, in work: WindowPendingWork?) {
            guard let work, appearance.ran?.id != id else {
                appearance.waiting = nil
                return
            }
            if appearance.waiting?.id != id {
                appearance.waiting = Waiting(
                    id: id,
                    token: work.begin(.scheduledRead)
                )
            }
        }

        /// The task or action started for `id`.
        func started(_ id: ID) {
            lock.withLock {
                appearance.ran = Ran(id: id)
                if appearance.waiting?.id == id { appearance.waiting = nil }
            }
        }
    }
#endif
