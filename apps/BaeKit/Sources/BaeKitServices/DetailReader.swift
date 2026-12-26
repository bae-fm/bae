import BaeKit
import BaeKitStore
import Foundation
import os.log

private let logger = Logger.bae("DetailReader")

/// One value a detail read delivered: the id it was read for, and that
/// item's detail, or `nil` once no such item exists.
public struct KeyedDetailDelivery<Value: Sendable, Id: Hashable & Sendable>:
    Sendable
{
    public let id: Id?
    public let value: Value?

    public init(id: Id?, value: Value?) {
        self.id = id
        self.value = value
    }
}

/// A delivery of a read whose items are named by text ids.
public typealias DetailDelivery<Value: Sendable> = KeyedDetailDelivery<
    Value, String
>

/// A detail view's live read: the id it shows changes in place, and each
/// value names the id it answers.
public struct KeyedDetailQuery<Value: Sendable, Id: Hashable & Sendable>:
    Sendable
{
    public let setId: @Sendable (Id) throws -> Void
    public let values: PulledValues<KeyedDetailDelivery<Value, Id>>

    public init(
        setId: @escaping @Sendable (Id) throws -> Void,
        values: PulledValues<KeyedDetailDelivery<Value, Id>>
    ) {
        self.setId = setId
        self.values = values
    }
}

/// A read whose items are named by text ids.
public typealias DetailQuery<Value: Sendable> = KeyedDetailQuery<Value, String>

/// One detail view's read of the item it shows, open while the view shows
/// an item: showing another item moves the read in place instead of opening
/// another, and `close` ends it when the view stops showing one. Each value
/// is handed on only while it answers the item shown now.
@MainActor
public final class KeyedDetailReader<Value: Sendable, Id: Hashable & Sendable> {
    private let open: (Id) throws -> KeyedDetailQuery<Value, Id>
    private let onValue: @MainActor (Id, Value?) -> Void
    private let onError: @MainActor (Id, any Error) -> Void
    /// The read open now, from the first `show` until `close` or a `retry`
    /// that opens another.
    private var opened: OpenRead?
    /// The item shown now, or `nil` before the first `show` and after
    /// `close`.
    public private(set) var id: Id?

    /// A reader whose `open` opens the read of the id the reader passes it.
    public init(
        opening open: @escaping (Id) throws -> KeyedDetailQuery<Value, Id>,
        onValue: @escaping @MainActor (Id, Value?) -> Void,
        onError: @escaping @MainActor (Id, any Error) -> Void
    ) {
        self.open = open
        self.onValue = onValue
        self.onError = onError
    }

    /// A reader whose `open` opens a read of no id, which the reader then
    /// moves to the id shown.
    public convenience init(
        open: @escaping () -> KeyedDetailQuery<Value, Id>,
        onValue: @escaping @MainActor (Id, Value?) -> Void,
        onError: @escaping @MainActor (Id, any Error) -> Void
    ) {
        self.init(
            opening: { id in
                let query = open()
                try query.setId(id)
                return query
            },
            onValue: onValue,
            onError: onError
        )
    }

    /// Show `id`, opening the read on first use.
    public func show(_ id: Id) {
        guard id != self.id || opened == nil else { return }
        self.id = id
        request(id)
    }

    /// Read the item shown now again on a fresh read, after one failed.
    public func retry() {
        guard let id else { return }
        closeRead()
        request(id)
    }

    /// Stop showing anything and end the read.
    public func close() {
        id = nil
        closeRead()
    }

    private func request(_ id: Id) {
        do {
            if let opened {
                try opened.query.setId(id)
                #if DEBUG
                    self.opened?.moved(to: id)
                #endif
            }
            else {
                try openRead(id)
            }
        }
        catch {
            // A move that fails leaves the read, and what it owes, as it was.
            report(error)
        }
    }

    private func openRead(_ id: Id) throws {
        let query = try open(id)
        opened = OpenRead(
            on: id,
            query: query,
            deliveries: ScreenSubscription(
                query.values,
                onValue: { [weak self] delivery in
                    guard let self else { return }
                    #if DEBUG
                        // The subscription ends its count of the first answer
                        // and calls this in one run of the main actor, so a
                        // test's settle wait, which runs there, does not see
                        // zero before a moved item's wait starts.
                        self.opened?.delivered(delivery.id)
                    #endif
                    guard let id = delivery.id, id == self.id else { return }
                    self.onValue(id, delivery.value)
                },
                onError: { [weak self] error in self?.readFailed(error) }
            )
        )
    }

    /// Take a failure that the read's subscription delivers, which answers
    /// what the read owes.
    private func readFailed(_ error: any Error) {
        #if DEBUG
            opened?.owedAnswer = .nothing
        #endif
        report(error)
    }

    private func report(_ error: any Error) {
        if let id {
            onError(id, error)
        }
        else {
            // Nothing is shown to report it on; the read goes on.
            logger.warning(
                "detail read failed while showing nothing: \(String(reflecting: error))"
            )
        }
    }

    private func closeRead() {
        opened?.deliveries.stop()
        opened = nil
    }

    /// A read the reader opened, with the subscription that hands on its
    /// values.
    private struct OpenRead {
        let query: KeyedDetailQuery<Value, Id>
        let deliveries:
            ScreenSubscription<PulledValues<KeyedDetailDelivery<Value, Id>>>
        #if DEBUG
            /// The item the read is on: the one it opened with, then each one
            /// that `setId` took.
            private var item: Id
            /// What a hosted test still waits for from this read.
            var owedAnswer = OwedAnswer.firstAnswer
        #endif

        init(
            on item: Id,
            query: KeyedDetailQuery<Value, Id>,
            deliveries: ScreenSubscription<
                PulledValues<KeyedDetailDelivery<Value, Id>>
            >
        ) {
            self.query = query
            self.deliveries = deliveries
            #if DEBUG
                self.item = item
            #endif
        }

        #if DEBUG
            /// Record that the read moved to `id`, and count the wait for its
            /// value. A move to the item the read is on keeps its request, so
            /// no new value comes. A read that owes its first answer starts no
            /// wait, because `deliveries` counts that answer.
            mutating func moved(to id: Id) {
                guard id != item else { return }
                item = id
                if case .firstAnswer = owedAnswer { return }
                owedAnswer = movedItemAnswer()
            }

            /// Take a value of `id`. A value of the item the read is on ends
            /// the wait. A first answer for an item the read left starts the
            /// wait for the one it is on.
            mutating func delivered(_ id: Id?) {
                if id == item {
                    owedAnswer = .nothing
                }
                else if case .firstAnswer = owedAnswer {
                    owedAnswer = movedItemAnswer()
                }
            }

            private func movedItemAnswer() -> OwedAnswer {
                .movedItem(
                    ScreenReads.FirstValue(
                        count: query.values.unanswered ?? .screenReads
                    )
                )
            }
        #endif
    }

    #if DEBUG
        /// The answer of an open read that a hosted test waits for.
        private enum OwedAnswer {
            /// The read's first value or failure, which its `deliveries`
            /// subscription counts.
            case firstAnswer
            /// The value of the item the read moved to, counted until it
            /// arrives, the read fails or the read ends.
            case movedItem(ScreenReads.FirstValue)
            case nothing
        }
    #endif
}

/// A detail reader whose items are named by text ids.
public typealias DetailReader<Value: Sendable> = KeyedDetailReader<
    Value, String
>
