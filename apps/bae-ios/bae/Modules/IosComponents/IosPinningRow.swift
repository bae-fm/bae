import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI
import UIKit

/// Where an `IosPinningRow`'s release stands in the pin queue.
public enum IosPinningRowState {
    /// Waiting its turn: Queued to pin.
    case queued
    /// Pinning now: a bar filled to the share of its bytes done over the
    /// bytes so far, both following each value of the release's stream.
    case active(LatestSource<BridgeDownloadTransferProgress>)
    /// Waiting for an original on the computer that keeps the library: `line`
    /// says what is wrong with it, with Retry.
    case waiting(line: String, onRetry: () -> Void)
    /// Its pin failed: Could not pin, with Details and Retry.
    case failed(onDetails: () -> Void, onRetry: () -> Void)
}

/// One release on the Pinning screen: its `title` with Cancel (the circled
/// ×) on its line, its files and size (`detail`), then its `state`. A release
/// since removed from the library (no `title`) is named in secondary text,
/// so it doesn't read as a title.
public struct IosPinningRow: View {
    @CountsBody(IosPinningRow.self)
    private var countsBody

    private let title: String?
    private let detail: String
    private let state: IosPinningRowState
    private let onCancel: () -> Void

    public init(
        title: String?,
        detail: String,
        state: IosPinningRowState,
        onCancel: @escaping () -> Void
    ) {
        self.title = title
        self.detail = detail
        self.state = state
        self.onCancel = onCancel
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            HStack(spacing: ThemeSpace.related) {
                name
                    .lineLimit(1)
                    .truncationMode(.tail)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    // The name is read before Cancel, whose hit target
                    // reaches above it.
                    .accessibilitySortPriority(1)
                Button(action: onCancel) {
                    Image(systemName: "xmark.circle")
                        .themeIcon(.medium)
                        .foregroundStyle(Theme.textSecondary)
                        .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text("Cancel"))
            }
            // The Cancel button's hit target reaches past the row's line,
            // which keeps the line's own height.
            .padding(.vertical, -ThemeSpace.fieldInset)
            Text(verbatim: detail)
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
            stateView
        }
        .padding(.vertical, ThemeSpace.group)
        .padding(.horizontal, ThemeSpace.edge)
        .frame(maxWidth: .infinity, alignment: .leading)
        // The sort priority orders the row's own elements only.
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var name: some View {
        if let title {
            Text(verbatim: title)
                .themeText(.heading)
                .foregroundStyle(Theme.textPrimary)
        }
        else {
            Text(verbatim: BridgeQueuedRelease.titleText(nil))
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
        }
    }

    @ViewBuilder
    private var stateView: some View {
        switch state {
        case .queued:
            Text("Queued to pin")
                .themeText(.detail)
                .foregroundStyle(Theme.textSecondary)
        case .active(let progress):
            PinningProgress(source: progress)
        case .waiting(let line, let onRetry):
            IosNotice(
                Text(verbatim: BridgeAwaitedOriginal.waitingTitle),
                subtitle: Text(verbatim: line),
                tone: .warning,
                look: .quiet,
                primary: IosNoticeButton(label: Text("Retry"), action: onRetry)
            )
        case .failed(let onDetails, let onRetry):
            IosNotice(
                Text("Could not pin"),
                tone: .danger,
                look: .quiet,
                primary: IosNoticeButton(label: Text("Retry"), action: onRetry),
                secondary: IosNoticeButton(label: Text("Details"), action: onDetails)
            )
        }
    }
}

/// An active pin's bar over the bytes it has moved, which SwiftUI places
/// once: the stream hands a UIKit view each new progress of the release.
private struct PinningProgress: UIViewRepresentable {
    let source: LatestSource<BridgeDownloadTransferProgress>

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    @Environment(\.dynamicTypeSize)
    private var textSize

    func makeUIView(context _: Context) -> PinningProgressView {
        PinningProgressView(textSize: textSize)
    }

    func updateUIView(_ view: PinningProgressView, context _: Context) {
        view.track.accent = UIColor(accent.color(in: colorScheme))
        view.track.holdsStill = clockNow != nil
        view.textSize = textSize
        view.follow(source)
    }

    static func dismantleUIView(_ view: PinningProgressView, coordinator _: ()) {
        view.stopFollowing()
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView view: PinningProgressView,
        context _: Context
    ) -> CGSize? {
        CGSize(width: proposal.replacingUnspecifiedDimensions().width, height: view.height)
    }
}

/// The track, filled to the share of the release's bytes done, over the
/// bytes so far in secondary detail text, from each value the stream hands
/// it: the fill glides to a new share and the bytes show at once. Before the
/// first value the fill moves across the track.
final class PinningProgressView: UIView {
    let track = IosBarTrackView(thickness: 4)
    private let bytes = TickingUILabel()
    private var bytesText = ShownText<ShownBytesProgress> { bytes, locale in
        bytes.text(locale: locale)
    }
    private lazy var following = ValueFollowing<BridgeDownloadTransferProgress> {
        [weak self] progress, arrival in
        self?.show(progress, arrival: arrival)
    }

    /// The text size the view draws the bytes at.
    var textSize: DynamicTypeSize {
        didSet {
            guard textSize != oldValue else { return }
            setFont()
            invalidateIntrinsicContentSize()
            setNeedsLayout()
        }
    }

    /// The track, the gap and one line of the bytes.
    var height: CGFloat {
        track.thickness + ThemeSpace.inline + bytes.font.lineHeight.rounded(.up)
    }

    init(textSize: DynamicTypeSize) {
        self.textSize = textSize
        super.init(frame: .zero)
        setFont()
        bytes.textColor = UIColor(Theme.textSecondary)
        track.share = nil
        addSubview(track)
        addSubview(bytes)
        // The track is the progress bar named Pinning, and the bytes under it
        // are text of their own, as the board lists them.
        isAccessibilityElement = false
        track.isAccessibilityElement = true
        track.accessibilityLabel = String(localized: "Pinning")
        bytes.isAccessibilityElement = true
        accessibilityElements = [track, bytes]
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    func follow(_ source: LatestSource<BridgeDownloadTransferProgress>) {
        following.follow(source)
    }

    func stopFollowing() {
        following.stop()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        track.frame = CGRect(x: 0, y: 0, width: bounds.width, height: track.thickness)
        let top = track.thickness + ThemeSpace.inline
        bytes.frame = CGRect(x: 0, y: top, width: bounds.width, height: bounds.height - top)
    }

    private func setFont() {
        bytes.font = ThemeText.detail.uiFont(at: textSize).monospacedDigits
    }

    private func show(
        _ progress: BridgeDownloadTransferProgress?,
        arrival: FastValueArrival
    ) {
        guard let progress else {
            track.share = nil
            bytes.show("")
            return
        }
        track.show(share: progress.fraction, arrival: arrival)
        let words = bytesText.text(for: progress.shownBytes)
        bytes.show(words)
    }
}
