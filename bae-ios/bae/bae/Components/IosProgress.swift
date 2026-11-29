import BaeKit
import SwiftUI
import UIKit

/// A wait as a bar: the step a long call runs (`title`) over a 4-point track,
/// filled to the step's `fraction` (0 to 1), or a moving fill while the step
/// counts nothing (nil). The bar follows its call's stream (`steps`): SwiftUI
/// places it once, and a UIKit view reads the key's latest step on each
/// display frame, so a step's progress never reruns SwiftUI's update.
/// Between steps it draws nothing. VoiceOver reads the step and its share
/// done.
struct IosProgress<Step: Sendable & Equatable>: UIViewRepresentable {
    private let steps: LatestSource<Step>
    private let title: (Step) -> String
    private let fraction: (Step) -> Double?

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme

    init(
        steps: LatestSource<Step>,
        title: @escaping (Step) -> String,
        fraction: @escaping (Step) -> Double?
    ) {
        self.steps = steps
        self.title = title
        self.fraction = fraction
    }

    func makeUIView(context _: Context) -> IosProgressUIView<Step> {
        IosProgressUIView()
    }

    func updateUIView(_ view: IosProgressUIView<Step>, context _: Context) {
        view.accent = UIColor(accent.color(in: colorScheme))
        view.describe(title: title, fraction: fraction)
        view.follow(steps)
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
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: view.height
        )
    }
}

/// The step's words in body text over the track and its fill in the accent,
/// set from the stream on each display frame by `FrameFollowing`.
final class IosProgressUIView<Step: Sendable & Equatable>: UIView {
    private let label = UILabel()
    private let track = IosBarTrackView(thickness: 4)
    private lazy var following = FrameFollowing<Step>(view: self) {
        [weak self] step in
        self?.show(step)
    }
    private var title: (Step) -> String = { _ in "" }
    private var fraction: (Step) -> Double? = { _ in nil }

    var accent: UIColor {
        get { track.accent }
        set { track.accent = newValue }
    }

    /// The bar's height: one line of the step's words, the gap, the track.
    var height: CGFloat {
        label.font.lineHeight.rounded(.up) + ThemeSpace.related
            + track.thickness
    }

    init() {
        super.init(frame: .zero)
        label.font = ThemeText.body.uiFont
        label.adjustsFontForContentSizeCategory = true
        label.textColor = UIColor(Theme.textPrimary)
        label.textAlignment = .natural
        label.lineBreakMode = .byTruncatingTail
        addSubview(label)
        addSubview(track)
        label.isAccessibilityElement = false
        track.isAccessibilityElement = true
        track.accessibilityTraits = .updatesFrequently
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
    }

    /// Follow `steps`, showing at once what it holds.
    func follow(_ steps: LatestSource<Step>) {
        following.follow(steps)
    }

    func stopFollowing() {
        following.stop()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        let width = bounds.width
        let labelHeight = bounds.height - ThemeSpace.related - track.thickness
        label.frame = CGRect(x: 0, y: 0, width: width, height: labelHeight)
        track.frame = CGRect(
            x: 0,
            y: bounds.height - track.thickness,
            width: width,
            height: track.thickness
        )
    }

    private func show(_ step: Step?) {
        isHidden = step == nil
        guard let step else { return }
        let words = title(step)
        if label.text != words {
            label.text = words
            track.accessibilityLabel = words
        }
        let done = fraction(step)
        track.accessibilityValue = done?
            .formatted(
                .percent.precision(.fractionLength(0))
            )
        track.share = done
    }
}
