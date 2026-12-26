import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// Draws `content` with the latest value of the subscription `subscribe`
/// makes, and `nil` before its first value. The reader's task has the
/// subscription and ends it when the task is cancelled: when the view leaves,
/// as when its sheet closes, and when `id` changes. For the new `id` the
/// reader makes a new subscription, and draws `nil` until it delivers, or the
/// last value while it waits when `keepsLast` is set; when `subscribe` makes
/// none, the reader draws `nil`.
/// A failed pull shows on the window's error line, and one that fails before
/// the first value of the `id` asked for also runs `onFirstReadFailure`.
///
/// `content` also gets the `id` the value answers, which is the last `id`
/// the reader asked for only once the new read has delivered: a caller that
/// draws the value with what it was asked for draws that, not the new `id`.
/// The two come together or not at all.
///
/// The reader's task hangs on a stack that wraps `content`: a view that draws
/// nothing before the first value would not start it.
public struct SubscriptionReader<
    ID: Hashable,
    Value: Sendable,
    Content: View
>: View {
    @CountsBody(SubscriptionReader.self)
    private var countsBody

    let id: ID
    let subscribe: () -> PulledValues<Value>?
    /// Whether the last value stays until the new subscription delivers.
    let keepsLast: Bool
    let onFirstReadFailure: () -> Void
    @ViewBuilder
    let content: ((id: ID, value: Value)?) -> Content

    @Environment(UiStore.self)
    private var uiStore: UiStore?

    @State
    private var latest: (id: ID, value: Value)?

    public init(
        id: ID,
        subscribe: @escaping () -> PulledValues<Value>?,
        keepsLast: Bool,
        onFirstReadFailure: @escaping () -> Void = {},
        @ViewBuilder content:
            @escaping ((id: ID, value: Value)?) -> Content
    ) {
        self.id = id
        self.subscribe = subscribe
        self.keepsLast = keepsLast
        self.onFirstReadFailure = onFirstReadFailure
        self.content = content
    }

    /// A reader whose `content` needs only the value.
    public init(
        id: ID,
        subscribe: @escaping () -> PulledValues<Value>?,
        @ViewBuilder content: @escaping (Value?) -> Content
    ) {
        self.init(id: id, subscribe: subscribe, keepsLast: false) {
            content($0?.value)
        }
    }

    public var body: some View {
        VStack(spacing: 0) {
            content(latest)
        }
        .readTask(id: id) {
            if !keepsLast { latest = nil }
            guard let source = subscribe() else { return }
            let asked = id
            let subscription = ScreenSubscription(
                source,
                onValue: { latest = (asked, $0) },
                onError: { error in
                    if latest?.id != asked { onFirstReadFailure() }
                    uiStore?.showError(error)
                }
            )
            // Stopping in the handler, as the task is cancelled, keeps this
            // read from delivering after the next one opens.
            await withTaskCancellationHandler {
                await Task.untilCancelled()
            } onCancel: {
                subscription.stop()
            }
        }
        .countsLayout(countsBody)
    }
}
