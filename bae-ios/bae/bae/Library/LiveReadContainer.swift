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
    /// The read that runs while the view shows; Retry replaces it.
    @State
    private var reading: ScreenSubscription<PulledValues<Value>>?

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
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            content(state, read)
        }
        .task(id: key) {
            state = .reading
            read()
            await Task.untilCancelled()
            reading?.stop()
            reading = nil
        }
    }

    /// Open the read, in place of the one that runs.
    private func read() {
        reading?.stop()
        reading = nil
        do {
            reading = ScreenSubscription(
                try open(),
                onValue: { state = .read($0) },
                onError: { fail($0) }
            )
        }
        catch {
            fail(error)
        }
    }

    private func fail(_ error: any Error) {
        logger.error("a live read failed: \(String(reflecting: error))")
        guard let shown = DisplayError(error) else { return }
        state = .failed(shown)
    }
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
