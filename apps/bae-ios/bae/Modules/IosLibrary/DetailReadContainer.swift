import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("DetailReadContainer")

/// What a page's read of its item has answered.
enum DetailReadState<Value> {
    case reading
    case read(Value)
    /// The library no longer holds the item.
    case missing
    case failed(DisplayError)
}

extension DetailReadState {
    init(_ projection: LibraryProjectionState<Value>) where Value: Sendable {
        // A failed refresh keeps the last value beside its error, and the
        // page shows the failure.
        if let error = projection.error {
            self = .failed(error)
        }
        else if let value = projection.value {
            self = .read(value)
        }
        else {
            self = projection.delivered ? .missing : .reading
        }
    }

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

/// A page constructs its reader when it first has the library it needs.
@MainActor
final class DetailReaderBox<Reader> {
    private var current: Reader?

    func reader(make: () -> Reader) -> Reader {
        if let current { return current }
        let reader = make()
        current = reader
        return reader
    }
}

/// A page can restart a read without keeping a reference to the reader.
@MainActor
final class DetailReadRetry {
    fileprivate let requests = PassthroughSubject<Void, Never>()

    func send() { requests.send(()) }
}

/// Reads the item `id` names through the read `open` makes while the page
/// shows, moving the read to each new id, and draws what the read answered
/// with `content`, which gets Retry for a failed read.
struct DetailReadContainer<
    Value: Sendable,
    Id: Hashable & Sendable,
    Content: View
>: View {
    @CountsBody(DetailReadContainer.self)
    private var countsBody

    private let id: Id
    private let open: @MainActor @Sendable () -> KeyedDetailQuery<Value, Id>
    private let content: (DetailReadState<Value>, _ retry: @escaping () -> Void) -> Content

    @State
    private var state = DetailReadState<Value>.reading
    @State
    private var reader = DetailReaderSlot<Value, Id>()

    init(
        id: Id,
        open: @escaping @MainActor @Sendable () -> KeyedDetailQuery<Value, Id>,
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
        VStack(spacing: 0) {
            Color.clear.frame(height: 0)
            content(state) { reader.opened?.retry() }
        }
        .detailReading(
            id: id,
            open: open,
            state: $state,
            reader: Binding(get: { reader.opened }, set: { reader.opened = $0 })
        )
        .countsLayout(countsBody)
    }
}

/// Retry needs the running read. The view draws the read's result.
@MainActor
private final class DetailReaderSlot<Value: Sendable, Id: Hashable & Sendable> {
    var opened: KeyedDetailReader<Value, Id>?
}

extension View {
    /// Reads the item `id` names into `state` through the read `open` makes
    /// while this view shows, moving to each new id, and reads nothing while
    /// `id` is nil. `reader` holds the read, which Retry runs again.
    func detailReading<Value: Sendable, Id: Hashable & Sendable>(
        id: Id?,
        open: @escaping @MainActor @Sendable () -> KeyedDetailQuery<Value, Id>,
        state: Binding<DetailReadState<Value>>,
        reader: Binding<KeyedDetailReader<Value, Id>?>
    ) -> some View {
        readTaskOnAppearance(id: id) {
            guard let id else { return }
            let opened = detailReader(open: open) { state.wrappedValue = $0 }
            reader.wrappedValue = opened
            opened.show(id)
            await Task.untilCancelled()
            opened.close()
        }
    }

    func detailReading<Value: Sendable, Id: Hashable & Sendable>(
        id: Id,
        open: @escaping @MainActor @Sendable () -> KeyedDetailQuery<Value, Id>,
        retry: DetailReadRetry,
        receive: @escaping @MainActor @Sendable (DetailReadState<Value>) -> Void
    ) -> some View {
        readTaskOnAppearance(id: id) {
            let reader = detailReader(open: open, receive: receive)
            let requests = retry.requests.sink { reader.retry() }
            defer {
                requests.cancel()
                reader.close()
            }
            reader.show(id)
            await Task.untilCancelled()
        }
    }
}

@MainActor
private func detailReader<Value: Sendable, Id: Hashable & Sendable>(
    open: @escaping @MainActor @Sendable () -> KeyedDetailQuery<Value, Id>,
    receive: @escaping @MainActor (DetailReadState<Value>) -> Void
) -> KeyedDetailReader<Value, Id> {
    KeyedDetailReader(
        open: open,
        onValue: { _, value in receive(value.map { .read($0) } ?? .missing) },
        onError: { id, error in
            logger.error(
                "detail read of \(String(describing: id)) failed: \(String(reflecting: error))"
            )
            guard let shown = DisplayError(error) else { return }
            receive(.failed(shown))
        }
    )
}

/// A page whose read failed: `title` centred in the page, with Details,
/// which shows the causes, and Retry when another read can help.
struct DetailReadFailure: View {
    @CountsBody(DetailReadFailure.self)
    private var countsBody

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
            primary: error.offersRetry
                ? IosNoticeButton(label: Text("Retry"), action: retry) : nil,
            secondary: IosNoticeButton(label: Text("Details")) {
                messages.show(error)
            }
        )
        .padding(.horizontal, ThemeSpace.edge)
        .iosFillsScreen()
        .countsLayout(countsBody)
    }
}
