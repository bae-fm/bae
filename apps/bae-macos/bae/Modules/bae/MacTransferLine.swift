import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import StorageManager
import SwiftUI

/// One transfer line: its words, at the end how much of it is done or what
/// it waits for, then the button that pauses its queue, and under them its
/// bar.
struct MacTransferLine: View {
    @CountsBody(MacTransferLine.self)
    private var countsBody

    /// A queue a line pauses, and whether it is paused now.
    struct Queue {
        let kind: StorageQueueKind
        let paused: Bool

        init(_ kind: StorageQueueKind, paused: Bool) {
            self.kind = kind
            self.paused = paused
        }
    }

    /// What a line's bar shows.
    enum Bar {
        /// The share of a queue's batch of bytes, which the source gives now
        /// and after each change.
        case followed(LatestSource<Double>)
        /// The share the source gives, and the moving bar while it gives
        /// none.
        case followedOrMoving(LatestSource<Double>)
        /// A share that changes only as the line's count does.
        case share(Double)
        /// The moving bar, of a line with no share to show.
        case moving
    }

    let title: String
    let count: String?
    let queue: Queue?
    let bar: Bar

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            HStack(alignment: .center, spacing: ThemeSpace.related) {
                Text(title)
                Spacer(minLength: 0)
                HStack(spacing: ThemeSpace.compact) {
                    if let count {
                        Text(count)
                            .foregroundStyle(Theme.textSecondary)
                            .monospacedDigit()
                    }
                    if let queue {
                        QueuePauseButton(
                            queue: queue.kind,
                            paused: queue.paused,
                            placement: .activity
                        )
                    }
                }
            }
            switch bar {
            case .followed(let source):
                ShareBar(share: source)
                    .accessibilityLabel(title)
            case .followedOrMoving(let source):
                ShareBar(share: source, movesWithoutShare: true)
                    .accessibilityLabel(title)
            case .share(let share):
                ProgressTrackBar(progress: share)
                    .accessibilityLabel(title)
            case .moving:
                ProgressTrackBar(progress: nil)
                    .accessibilityLabel(title)
            }
        }
        .padding(.top, ThemeSpace.group)
        .padding(.bottom, ThemeSpace.group + ThemeSpace.inline)
        .countsLayout(countsBody)
    }
}
