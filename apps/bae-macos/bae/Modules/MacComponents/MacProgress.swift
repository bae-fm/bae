import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

extension BridgeCatalogApplyStep: ProgressStep {
    /// The step counts nothing, so it is its own key.
    public var titleKey: Self { self }
    public var title: String {
        bridgeCatalogApplyStepLine(step: self).localizedLine
    }
    /// A read of a catalog counts nothing.
    public var fraction: Double? { nil }
}

/// How a call's step shows. `line` is the name over its bar in a pane or
/// sheet, left-aligned in primary text. `stage` is the line of a screen the
/// call fills: the name over the bar in primary text, with what the screen
/// shows between steps centred. `note` is the name alone, as a row's note.
/// `ring` is a ring alone, which fills with the step's share and turns for a
/// step that counts nothing, at the end of a row whose note names the step;
/// VoiceOver calls it *Loading*.
public enum StepProgressLook {
    case line
    case stage
    case note
    case ring
}

/// The step a library's open, a setup call or a close runs, over a bar of
/// how much of it is done, from each value the call's stream hands it, up to
/// four a second: a new step's words show at once, and the bar glides within
/// a step. Between steps it is hidden. A step
/// starting or ending in the stream it follows tells `onStepping`, so SwiftUI
/// swaps what it shows only then, never as one moves.
final class StepProgressNSView<Step: ProgressStep>: NSView {
    private let label = NSTextField(labelWithString: "")
    private let bar: ProgressTrackNSView
    /// The ring of the ring look, which shows in place of the label and bar.
    private let ring: ProgressRingNSView?
    private let stack: NSStackView
    private lazy var following = ValueFollowing<Step> {
        [weak self] progress, arrival in self?.show(progress, arrival: arrival)
    }
    var onStepping: (Bool) -> Void = { _ in }
    /// The words a step shows under, for each of its title keys.
    var titled: (Step) -> String = { $0.title } {
        didSet { titledKey = nil }
    }
    /// The title key of the step the label words; nil until one is worded or
    /// after `titled` changes.
    private var titledKey: Step.TitleKey?
    /// Whether the line shows a step.
    private(set) var stepping = false
    /// Whether the line is starting to follow a stream, which shows what the
    /// stream holds during SwiftUI's update of the line.
    private var joining = false
    /// The line height a note takes: the detail role's.
    private var noteLine: CGFloat = 0

    var accent: NSColor {
        get { bar.accent }
        set {
            bar.accent = newValue
            ring?.color = newValue
        }
    }

    var reducesMotion = false {
        didSet { ring?.reducesMotion = reducesMotion }
    }

    var holdsStill: Bool {
        get { bar.holdsStill }
        set { bar.holdsStill = newValue }
    }

    init(accent: NSColor, look: StepProgressLook = .line) {
        bar = ProgressTrackNSView(
            progress: 0,
            accent: accent
        )
        bar.isHidden = look == .note
        ring = look == .ring ? ProgressRingNSView(color: accent) : nil
        stack = NSStackView(views: ring.map { [$0] } ?? [label, bar])
        super.init(frame: .zero)
        switch look {
        case .line:
            label.font = .systemFont(ofSize: NSFont.systemFontSize)
            label.textColor = NSColor(Theme.textPrimary)
        case .stage:
            label.font = .systemFont(ofSize: NSFont.systemFontSize)
            label.textColor = NSColor(Theme.textPrimary)
        case .note:
            label.font = ThemeText.detail.nsFont
            label.textColor = NSColor(Theme.textSecondary)
            guard let line = ThemeText.detail.macOSLine else {
                preconditionFailure("the detail text role has no line height")
            }
            noteLine = line
        case .ring:
            ring?.name = MacProgressRing.waitName
        }
        label.lineBreakMode = .byTruncatingTail
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = ThemeSpace.related
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: trailingAnchor),
            stack.topAnchor.constraint(equalTo: topAnchor),
        ])
        if let ring {
            NSLayoutConstraint.activate([
                ring.widthAnchor.constraint(
                    equalToConstant: ProgressRingLayers.side
                ),
                ring.heightAnchor.constraint(
                    equalToConstant: ProgressRingLayers.side
                ),
            ])
        }
        else {
            NSLayoutConstraint.activate([
                bar.widthAnchor.constraint(equalTo: stack.widthAnchor),
                // The label's width never follows its words, so a new title
                // lays nothing out.
                label.widthAnchor.constraint(equalTo: stack.widthAnchor),
                bar.heightAnchor.constraint(equalToConstant: bar.height),
            ])
        }
        isHidden = true
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// The line's height while a step runs.
    var steppingHeight: CGFloat {
        // A note is as tall as SwiftUI's detail text: the label's own fitting
        // height is a point shorter than the role's line.
        max(stack.fittingSize.height, noteLine)
    }

    /// Follow `progress`, showing at once what it holds. That show tells
    /// `onStepping` nothing: it runs in SwiftUI's update of the line, which
    /// mustn't change SwiftUI's state, and the line reads where a stream it
    /// starts to follow stands itself.
    func follow(_ progress: LatestSource<Step>) {
        joining = true
        following.follow(progress)
        joining = false
    }

    func stopFollowing() {
        following.stop()
    }

    private func show(_ progress: Step?, arrival: FastValueArrival) {
        if let progress {
            // A new step's bar starts where the step stands, at once.
            let sameStep = progress.titleKey == titledKey
            if !sameStep {
                titledKey = progress.titleKey
                let title = titled(progress)
                label.stringValue = title
                bar.setAccessibilityLabel(title)
            }
            let arrival = sameStep ? arrival : .current
            if let ring {
                ring.show(step: progress.fraction, arrival: arrival)
            }
            else {
                bar.show(progress.fraction, arrival: arrival)
            }
        }
        let stepping = progress != nil
        isHidden = !stepping
        guard stepping != self.stepping else { return }
        self.stepping = stepping
        if !joining {
            onStepping(stepping)
        }
    }
}

/// SwiftUI's place for a call's steps: it hands the native line the call's
/// stream, never a value, and takes no room between steps.
private struct StepProgressBar<Step: ProgressStep>: NSViewRepresentable {
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    @Environment(\.accessibilityReduceMotion)
    private var reducesMotion
    let steps: LatestSource<Step>
    let look: StepProgressLook
    let titled: (Step) -> String
    let onStepping: (Bool) -> Void

    func makeNSView(context _: Context) -> StepProgressNSView<Step> {
        let view = StepProgressNSView<Step>(accent: fill, look: look)
        view.holdsStill = clockNow != nil
        view.reducesMotion = reducesMotion
        view.onStepping = onStepping
        view.titled = titled
        view.follow(steps)
        return view
    }

    func updateNSView(_ view: StepProgressNSView<Step>, context _: Context) {
        view.accent = fill
        view.holdsStill = clockNow != nil
        view.reducesMotion = reducesMotion
        view.onStepping = onStepping
        view.titled = titled
        view.follow(steps)
    }

    static func dismantleNSView(
        _ view: StepProgressNSView<Step>,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: StepProgressNSView<Step>,
        context _: Context
    ) -> CGSize? {
        if look == .ring {
            let side = nsView.stepping ? ProgressRingLayers.side : 0
            return CGSize(width: side, height: side)
        }
        return CGSize(
            width: proposal.width ?? 0,
            height: nsView.stepping ? nsView.steppingHeight : 0
        )
    }

    private var fill: NSColor {
        NSColor(accent.color(in: colorScheme))
    }
}

/// A step's name over a bar, in the pane or sheet it runs in: the name in
/// primary text, the bar 4pt high under it. The view draws the values its
/// container passes it; the container reads the stream that moves the bar.
public struct MacProgress<Bar: View>: View {
    @CountsBody(MacProgress.self)
    private var countsBody

    let title: String
    let bar: Bar

    public init(title: String, bar: Bar) {
        self.title = title
        self.bar = bar
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            Text(title)
                .cutLine(.prose)
                .foregroundStyle(Theme.textPrimary)
            bar
                .frame(height: ProgressTrackNSView.trackHeight)
                .accessibilityLabel(title)
        }
        .countsLayout(countsBody)
    }
}

/// Follows the step streams of a library's open and of setup calls, and draws
/// the step as `MacProgress` does, but natively: the stream hands the step's
/// name and its bar each value, so a moving fraction runs no SwiftUI update. What shows while a library opens or a
/// setup call runs: `idle` until the
/// call runs a step, then the step's name over a bar of how much of it is
/// done, in its place; with the `note` look, the name alone, for a line whose
/// row shows a ring already; with the `ring` look, that ring. `titled` words
/// each step; by default its own
/// title. With no call to follow, `idle` alone. Whether a step
/// runs is read from the call's stream as the line starts to follow it, and
/// set as the native line tells a step starting or ending.
public struct MacProgressContainer<Step: ProgressStep, Idle: View>: View {
    @CountsBody(MacProgressContainer.self)
    private var countsBody

    let steps: LatestSource<Step>?
    let look: StepProgressLook
    let titled: (Step) -> String
    let idle: Idle
    @State
    private var stepping: Bool

    public init(
        steps: LatestSource<Step>?,
        look: StepProgressLook = .line,
        titled: @escaping (Step) -> String = { $0.title },
        @ViewBuilder idle: () -> Idle
    ) {
        self.steps = steps
        self.look = look
        self.titled = titled
        self.idle = idle()
        _stepping = State(initialValue: steps?.holdsValue ?? false)
    }

    public var body: some View {
        VStack(alignment: look == .stage ? .center : .leading, spacing: 0) {
            if !stepping || steps == nil {
                idle
            }
            if let steps {
                StepProgressBar(
                    steps: steps,
                    look: look,
                    titled: titled
                ) { started in
                    stepping = started
                }
            }
        }
        .onChange(of: steps) { _, steps in
            stepping = steps?.holdsValue ?? false
        }
        .countsLayout(countsBody)
    }
}

/// How wide a call's line is where it stands alone, on a loading screen.
public enum StepProgressLayout {
    public static let width: CGFloat = 360
}
