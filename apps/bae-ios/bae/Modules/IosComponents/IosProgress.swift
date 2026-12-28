import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI
import UIKit

/// How an `IosProgress` shows its step.
public enum IosProgressLook {
    /// The step's words in body text over its bar.
    case bar
    /// The step's words alone in secondary detail text, as a row's subtitle
    /// whose row shows a ring already.
    case note
    /// A ring alone, which fills with the step's share and turns for a step
    /// that counts nothing, at the end of a row whose subtitle names the step.
    case ring
}

/// A wait as a bar: the step a long call runs (`title`) over a 4-point track,
/// filled to the step's `fraction` (0 to 1), or a moving fill while the step
/// counts nothing (nil); with the `note` look, the step's words alone, and
/// with the `ring` look, a ring alone. The
/// bar follows its call's stream (`steps`): SwiftUI places it once, and the
/// stream hands a UIKit view each new step, up to four a second, whose words
/// show at once and whose bar glides within the step, so a step's progress
/// never reruns SwiftUI's update. Between steps it takes no room,
/// and a step starting or ending tells `onStepping`, so SwiftUI swaps what
/// it shows only then. VoiceOver reads the step's words, then the bar
/// named by them with its share done, as the board lists them.
struct IosProgress<Step: ProgressStep>: UIViewRepresentable {
    private let source: Source
    private let title: (Step) -> String
    private let fraction: (Step) -> Double?
    private let look: IosProgressLook
    private let onStepping: (Bool) -> Void

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    @Environment(\.dynamicTypeSize)
    private var textSize
    @Environment(\.accessibilityReduceMotion)
    private var reducesMotion

    init(
        steps: LatestSource<Step>,
        title: @escaping (Step) -> String,
        fraction: @escaping (Step) -> Double?,
        look: IosProgressLook = .bar,
        onStepping: @escaping (Bool) -> Void = { _ in }
    ) {
        self.source = .stream(steps)
        self.title = title
        self.fraction = fraction
        self.look = look
        self.onStepping = onStepping
    }

    /// Where the bar's step comes from.
    private enum Source {
        /// A stream the bar follows.
        case stream(LatestSource<Step>)
        /// A step that shows as it is, with no stream to follow.
        case fixed(Step)
    }

    func makeUIView(context _: Context) -> IosProgressUIView<Step> {
        IosProgressUIView(look: look, textSize: textSize)
    }

    func updateUIView(_ view: IosProgressUIView<Step>, context _: Context) {
        view.color(accent: accent.color(in: colorScheme), scheme: colorScheme)
        view.holdsStill = clockNow != nil
        view.reducesMotion = reducesMotion
        view.textSize = textSize
        view.describe(title: title, fraction: fraction)
        view.onStepping = onStepping
        switch source {
        case .stream(let steps): view.follow(steps)
        case .fixed(let step): view.show(fixed: step)
        }
    }

    static func dismantleUIView(
        _ view: IosProgressUIView<Step>,
        coordinator _: ()
    ) {
        view.stopFollowing()
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView view: IosProgressUIView<Step>,
        context _: Context
    ) -> CGSize? {
        if look == .ring {
            let side = view.stepping ? IosProgressRing.side : 0
            return CGSize(width: side, height: side)
        }
        return CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: view.stepping ? view.height : 0
        )
    }
}

/// A step that is only its words and counts nothing.
struct IosProgressMessage: ProgressStep {
    let title: String
    var titleKey: String { title }
    var fraction: Double? { nil }
}

extension IosProgress where Step == IosProgressMessage {
    /// A bar over `message`, whose fill moves while the wait lasts.
    init(message: String) {
        source = .fixed(IosProgressMessage(title: message))
        title = { $0.title }
        fraction = { $0.fraction }
        look = .bar
        onStepping = { _ in }
    }
}

extension IosProgress {
    /// A bar that words each step by its own title and counts it by its own
    /// fraction.
    init(
        steps: LatestSource<Step>,
        look: IosProgressLook = .bar,
        onStepping: @escaping (Bool) -> Void = { _ in }
    ) {
        self.init(
            steps: steps,
            title: { $0.title },
            fraction: { $0.fraction },
            look: look,
            onStepping: onStepping
        )
    }
}

/// What shows while a call runs: `idle` until the call runs a step, then the
/// step over its bar in its place, or with the `note` look its words alone,
/// or with the `ring` look its ring.
/// With no call to follow, `idle` alone. Whether a step runs is read from the
/// call's stream as the bar starts to follow it, and set as the native bar
/// tells a step starting or ending.
public struct IosProgressContainer<Step: ProgressStep, Idle: View>: View {
    @CountsBody(IosProgressContainer.self)
    private var countsBody

    private let steps: LatestSource<Step>?
    private let look: IosProgressLook
    private let idle: Idle
    @State
    private var stepping: Bool

    public init(
        steps: LatestSource<Step>?,
        look: IosProgressLook = .bar,
        @ViewBuilder idle: () -> Idle
    ) {
        self.steps = steps
        self.look = look
        self.idle = idle()
        _stepping = State(initialValue: steps?.holdsValue ?? false)
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if !stepping || steps == nil {
                idle
            }
            if let steps {
                IosProgress(steps: steps, look: look) { started in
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

extension IosProgressLook {
    /// The text role the step's words take.
    fileprivate var text: ThemeText {
        switch self {
        case .bar: .body
        case .note, .ring: .detail
        }
    }
}

/// The step's words in body text over the track and its fill in the accent,
/// or the words alone in secondary detail text, from each value
/// `ValueFollowing` hands it.
final class IosProgressUIView<Step: ProgressStep>: UIView {
    private let label = UILabel()
    private let track = IosBarTrackView(thickness: 4)
    /// The ring of the ring look, which shows in place of the words and bar.
    private let ring = IosProgressRingView()
    private let look: IosProgressLook
    private lazy var following = ValueFollowing<Step> {
        [weak self] step, arrival in
        self?.show(step, arrival: arrival)
    }
    private var title: (Step) -> String = { _ in "" }
    /// The title key of the step the label words; nil until one is worded or
    /// after `describe` gives new words. A new count of the same step keeps
    /// its words, so the view words a step only when its key changes.
    private var titledKey: Step.TitleKey?
    private var fraction: (Step) -> Double? = { _ in nil }
    var onStepping: (Bool) -> Void = { _ in }
    /// Whether the view shows a step.
    private(set) var stepping = false
    /// Whether the view is starting to follow a stream, which shows what the
    /// stream holds during SwiftUI's update of the view.
    private var joining = false

    /// Colors the bar's fill or the ring for `scheme`.
    func color(accent: Color, scheme: ColorScheme) {
        track.accent = UIColor(accent)
        ring.color(accent: accent, scheme: scheme)
    }

    var holdsStill: Bool {
        get { track.holdsStill }
        set {
            track.holdsStill = newValue
            ring.ring.holdsStill = newValue
        }
    }

    var reducesMotion: Bool {
        get { ring.ring.reducesMotion }
        set { ring.ring.reducesMotion = newValue }
    }

    /// The text size the view draws the step's words at.
    var textSize: DynamicTypeSize {
        didSet {
            guard textSize != oldValue else { return }
            setFont()
            invalidateIntrinsicContentSize()
            setNeedsLayout()
        }
    }

    /// The view's height: one line of the step's words, then for a bar the
    /// gap and the track.
    var height: CGFloat {
        let line = look.text.uiLineHeight(at: textSize)
        switch look {
        case .bar: return line + ThemeSpace.related + track.thickness
        case .note: return line
        case .ring: return IosProgressRing.side
        }
    }

    init(look: IosProgressLook, textSize: DynamicTypeSize) {
        self.look = look
        self.textSize = textSize
        super.init(frame: .zero)
        switch look {
        case .bar:
            label.textColor = UIColor(Theme.textPrimary)
            addSubview(track)
        case .note:
            label.textColor = UIColor(Theme.textSecondary)
            label.isAccessibilityElement = true
            label.accessibilityTraits = .updatesFrequently
        case .ring:
            addSubview(ring)
        }
        setFont()
        label.textAlignment = .natural
        label.lineBreakMode = .byTruncatingTail
        if look != .ring {
            addSubview(label)
        }
        isHidden = true
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// How the view reads a step's words and its share done.
    func describe(
        title: @escaping (Step) -> String,
        fraction: @escaping (Step) -> Double?
    ) {
        self.title = title
        self.fraction = fraction
        titledKey = nil
    }

    /// Follow `steps`, showing at once what it holds. That show tells
    /// `onStepping` nothing: it runs in SwiftUI's update of the view, which
    /// mustn't change SwiftUI's state, and the view's container reads where a
    /// stream it starts to follow stands itself.
    func follow(_ steps: LatestSource<Step>) {
        joining = true
        following.follow(steps)
        joining = false
    }

    /// Show `step` as it is.
    func show(fixed step: Step) {
        show(step, arrival: .current)
    }

    func stopFollowing() {
        following.stop()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        let width = bounds.width
        switch look {
        case .note:
            label.frame = bounds
            return
        case .ring:
            ring.frame = bounds
            return
        case .bar:
            break
        }
        let labelHeight = bounds.height - ThemeSpace.related - track.thickness
        label.frame = CGRect(x: 0, y: 0, width: width, height: labelHeight)
        track.frame = CGRect(
            x: 0,
            y: bounds.height - track.thickness,
            width: width,
            height: track.thickness
        )
    }

    private func setFont() {
        label.font = look.text.uiFont(at: textSize)
    }

    private func show(_ step: Step?, arrival: FastValueArrival) {
        if let step {
            // A new step's bar starts where the step stands, at once.
            let sameStep = step.titleKey == titledKey
            if !sameStep {
                titledKey = step.titleKey
                let words = title(step)
                label.text = words
                track.accessibilityLabel = words
            }
            let arrival = sameStep ? arrival : .current
            if look == .ring {
                ring.ring.show(step: fraction(step), arrival: arrival)
            }
            else {
                track.show(share: fraction(step), arrival: arrival)
            }
        }
        let stepping = step != nil
        isHidden = !stepping
        guard stepping != self.stepping else { return }
        self.stepping = stepping
        invalidateIntrinsicContentSize()
        if !joining {
            onStepping(stepping)
        }
    }
}
