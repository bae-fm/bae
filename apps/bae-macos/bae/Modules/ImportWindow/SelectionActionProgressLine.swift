import AppKit
import BaeKit
import BaeKitStore
import MacComponents
import SwiftUI

/// How far a bulk action over the selection has got: what it does to how many
/// folders, over a bar of the ones it has finished, which glides to each
/// progress its stream hands it, up to four a second, with no SwiftUI update.
final class SelectionActionProgressNSView: NSView {
    private let action: BridgeCandidateAction
    private let label = NSTextField(labelWithString: "")
    private let bar: ProgressTrackNSView
    /// The folder count the label words; nil until it words one.
    private var wordedTotal: UInt64?
    private lazy var following = ValueFollowing<BridgeSelectionActionProgress> {
        [weak self] progress, arrival in self?.show(progress, arrival: arrival)
    }

    var accent: NSColor {
        get { bar.accent }
        set { bar.accent = newValue }
    }

    var holdsStill: Bool {
        get { bar.holdsStill }
        set { bar.holdsStill = newValue }
    }

    init(action: BridgeCandidateAction, accent: NSColor) {
        self.action = action
        bar = ProgressTrackNSView(progress: 0, accent: accent)
        super.init(frame: .zero)
        label.font = .systemFont(ofSize: NSFont.systemFontSize)
        label.lineBreakMode = .byTruncatingTail
        label.textColor = NSColor(Theme.textPrimary)
        let stack = NSStackView(views: [label, bar])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = ThemeSpace.related
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor),
            stack.topAnchor.constraint(equalTo: topAnchor),
            stack.bottomAnchor.constraint(equalTo: bottomAnchor),
            bar.widthAnchor.constraint(equalTo: stack.widthAnchor),
            // The label's width never follows its words, so a new count lays
            // nothing out.
            label.widthAnchor.constraint(equalTo: stack.widthAnchor),
            bar.heightAnchor.constraint(
                equalToConstant: ProgressTrackNSView.trackHeight
            ),
        ])
        show(nil, arrival: .current)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    func follow(_ progress: LatestSource<BridgeSelectionActionProgress>) {
        following.follow(progress)
    }

    func stopFollowing() {
        following.stop()
    }

    /// Before the action counts its folders, it names none, and its bar
    /// moves without a count. The label words the count only when it changes.
    private func show(
        _ progress: BridgeSelectionActionProgress?,
        arrival: FastValueArrival
    ) {
        let total = progress?.total ?? 0
        if total != wordedTotal {
            wordedTotal = total
            label.stringValue = action.label(count: Int(total))
            bar.setAccessibilityLabel(label.stringValue)
        }
        bar.show(progress == nil ? 0 : progress?.fraction, arrival: arrival)
    }
}

/// SwiftUI's place for a bulk action's progress: it hands the native line its
/// action and stream, never a value.
struct SelectionActionProgressLine: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    let action: BridgeCandidateAction
    let progress: LatestSource<BridgeSelectionActionProgress>

    func makeNSView(context _: Context) -> SelectionActionProgressNSView {
        let view = SelectionActionProgressNSView(action: action, accent: fill)
        view.holdsStill = clockNow != nil
        view.follow(progress)
        return view
    }

    func updateNSView(
        _ view: SelectionActionProgressNSView,
        context _: Context
    ) {
        view.accent = fill
        view.holdsStill = clockNow != nil
        view.follow(progress)
    }

    /// The line is as wide as it is offered and as tall as its label and bar,
    /// never as tall as the room around it.
    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: SelectionActionProgressNSView,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: nsView.fittingSize.height
        )
    }

    static func dismantleNSView(
        _ view: SelectionActionProgressNSView,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }
}
