import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("LiveReadContainer")

/// What a view's live read has answered: nothing yet, its latest value, or
/// why its latest read failed.
enum LiveReadState<Value> {
    case reading
    case read(Value)
    case failed(DisplayError)
}

/// Reads the values of the read `open` makes while the view shows, and
/// draws what the read answered with `content`, which gets Retry for a
/// failed read: Retry opens the read again. A read that asks for something
/// else, such as another person's, names it by `key`: a new key opens the
/// read again. `open` may throw, which ends the read as a failed one.
struct LiveReadContainer<Value: Sendable, Content: View>: View {
    private let key: AnyHashable
    private let open: () throws -> PulledValues<Value>
    private let content: (LiveReadState<Value>, _ retry: @escaping () -> Void) -> Content

    @State
    private var state = LiveReadState<Value>.reading
    /// How many times Retry opened the read again: with the key, it names
    /// the read the view's task opens.
    @State
    private var retries = 0
    /// How many reads the view's tasks have opened. Only the latest one
    /// changes `state`: SwiftUI can begin a task for a new key, or for the
    /// view shown again, before the task it ends has stopped its read.
    @State
    private var openings = 0

    init(
        key: AnyHashable = 0,
        open: @escaping () throws -> PulledValues<Value>,
        @ViewBuilder content:
            @escaping (LiveReadState<Value>, _ retry: @escaping () -> Void) -> Content
    ) {
        self.key = key
        self.open = open
        self.content = content
    }

    var body: some View {
        // A view that is always there carries the task: SwiftUI runs no task
        // on an empty view, as a sheet draws while it reads.
        VStack(spacing: 0) {
            Color.clear.frame(height: 0)
            content(state) { retries += 1 }
        }
        .task(id: Opening(key: key, retries: retries)) {
            // Each task stops only the read it opened.
            let reading = read()
            await Task.untilCancelled()
            reading?.stop()
        }
    }

    /// Open the read, which changes `state` until another opens; nil when
    /// `open` throws, which fails it.
    private func read() -> ScreenSubscription<PulledValues<Value>>? {
        openings += 1
        let opening = openings
        state = .reading
        do {
            return ScreenSubscription(
                try open(),
                onValue: { value in
                    guard openings == opening else { return }
                    state = .read(value)
                },
                onError: { error in
                    guard openings == opening else { return }
                    fail(error)
                }
            )
        }
        catch {
            fail(error)
            return nil
        }
    }

    private func fail(_ error: any Error) {
        logger.error("a live read failed: \(String(reflecting: error))")
        guard let shown = DisplayError(error) else { return }
        state = .failed(shown)
    }
}

/// What the view's task reads: the key's read, opened again by each Retry.
private struct Opening: Hashable {
    let key: AnyHashable
    let retries: Int
}

extension LiveReadState {
    /// The value the read last answered, nil until it has.
    var value: Value? {
        if case .read(let value) = self {
            value
        }
        else {
            nil
        }
    }

    /// Why the read failed, nil while it has not.
    var failure: DisplayError? {
        if case .failed(let error) = self {
            error
        }
        else {
            nil
        }
    }
}
