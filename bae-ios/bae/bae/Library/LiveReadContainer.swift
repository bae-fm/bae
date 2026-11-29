import BaeKit
import SwiftUI

/// What a view's live read has answered: nothing yet, its latest value, or
/// why its latest read failed.
enum LiveReadState<Value> {
    case reading
    case read(Value)
    case failed(DisplayError)
}

/// Reads the values of the read `open` makes while the view shows, and
/// draws what the read answered with `content`, which gets Retry for a
/// failed read: Retry opens the read again.
struct LiveReadContainer<Value: Sendable, Content: View>: View {
    private let open: () -> PulledValues<Value>
    private let content: (LiveReadState<Value>, _ retry: @escaping () -> Void) -> Content

    @State
    private var state = LiveReadState<Value>.reading
    /// The read that runs while the view shows; Retry replaces it.
    @State
    private var reading: ScreenSubscription<PulledValues<Value>>?

    init(
        open: @escaping () -> PulledValues<Value>,
        @ViewBuilder content:
            @escaping (LiveReadState<Value>, _ retry: @escaping () -> Void) -> Content
    ) {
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
        .task {
            read()
            await Task.untilCancelled()
            reading?.stop()
            reading = nil
        }
    }

    /// Open the read, in place of the one that runs.
    private func read() {
        reading?.stop()
        reading = ScreenSubscription(
            open(),
            onValue: { state = .read($0) },
            onError: { error in
                guard let shown = DisplayError(error) else { return }
                state = .failed(shown)
            }
        )
    }
}
