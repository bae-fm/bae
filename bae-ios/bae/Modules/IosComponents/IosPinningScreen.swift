import BaeKit
import BaeKitViews
import SwiftUI

/// What the Pinning screen's queue allows: Retry once a pin has `failed`,
/// Pause or, while `paused`, Resume once the queue has an entry; neither
/// while nothing pins (`idle`).
public struct IosPinningState: Equatable {
    let failed: Bool
    let paused: Bool
    let idle: Bool

    public init(
        failed: Bool,
        paused: Bool,
        idle: Bool
    ) {
        self.failed = failed
        self.paused = paused
        self.idle = idle
    }
}

/// The Pinning screen, which the Activity sheet's pinning line opens: an
/// `IosScreen` titled Pinning with Back to the library (`back`), Retry and
/// Pause or Resume at the bar's end as `state` allows them, over `content`.
public struct IosPinningScreen<Content: View>: View {
    @CountsBody(IosPinningScreen.self)
    private var countsBody

    private let back: Text
    private let state: IosPinningState
    private let onRetry: () -> Void
    private let onPause: () -> Void
    private let content: Content

    public init(
        back: Text,
        state: IosPinningState,
        onRetry: @escaping () -> Void,
        onPause: @escaping () -> Void,
        @ViewBuilder content: () -> Content
    ) {
        self.back = back
        self.state = state
        self.onRetry = onRetry
        self.onPause = onPause
        self.content = content()
    }

    public var body: some View {
        IosScreen(Text("Pinning"), back: back) {
            IosButton(Text("Retry"), kind: .plain, off: !state.failed, action: onRetry)
            IosButton(
                state.paused ? Text("Resume") : Text("Pause"),
                kind: .plain,
                off: state.idle,
                action: onPause
            )
        } content: {
            content
        }
        .countsLayout(countsBody)
    }
}
