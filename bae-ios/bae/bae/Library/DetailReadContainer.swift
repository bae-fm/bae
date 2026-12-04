import BaeKit
import SwiftUI

/// What a page's read of its item has answered.
enum DetailReadState<Value> {
    case reading
    case read(Value)
    /// The library no longer holds the item.
    case missing
    case failed(DisplayError)
}

extension DetailReadState {
    /// The item the read last answered, nil until it has.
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

/// Reads the item `id` names through the read `open` makes while the page
/// shows, moving the read to each new id, and draws what the read answered
/// with `content`, which gets Retry for a failed read.
struct DetailReadContainer<
    Value: Sendable,
    Id: Hashable & Sendable,
    Content: View
>: View {
    private let id: Id
    private let open: () -> KeyedDetailQuery<Value, Id>
    private let content: (DetailReadState<Value>, _ retry: @escaping () -> Void) -> Content

    @State
    private var state = DetailReadState<Value>.reading
    @State
    private var reader: KeyedDetailReader<Value, Id>?

    init(
        id: Id,
        open: @escaping () -> KeyedDetailQuery<Value, Id>,
        @ViewBuilder content:
            @escaping (DetailReadState<Value>, _ retry: @escaping () -> Void) -> Content
    ) {
        self.id = id
        self.open = open
        self.content = content
    }

    var body: some View {
        // A view that is always there carries the task: SwiftUI runs no task
        // on the empty view a page draws while it reads.
        ZStack(alignment: .top) {
            Color.clear.frame(height: 0)
            content(state) { reader?.retry() }
        }
        .task(id: id) {
            let reader = KeyedDetailReader<Value, Id>(
                open: open,
                onValue: { _, value in
                    state = value.map { .read($0) } ?? .missing
                },
                onError: { _, error in
                    guard let shown = DisplayError(error) else { return }
                    state = .failed(shown)
                }
            )
            self.reader = reader
            reader.show(id)
            await Task.untilCancelled()
            reader.close()
        }
    }
}

/// A page whose read failed: `title` centred in the page, with Details,
/// which shows the causes, and Retry.
struct DetailReadFailure: View {
    let title: Text
    let error: DisplayError
    let retry: () -> Void

    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        IosNotice(
            title,
            tone: .danger,
            look: .centered,
            primary: IosNoticeButton(label: Text("Retry"), action: retry),
            secondary: IosNoticeButton(label: Text("Details")) {
                messages.show(error)
            }
        )
        .padding(.horizontal, ThemeSpace.edge)
        .iosFillsScreen()
    }
}
