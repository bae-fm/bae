import BaeKit
import SwiftUI
import UIKit

/// One line of words that follows one key of a fast stream: SwiftUI places
/// it once, and a UIKit label reads the key's latest value on each display
/// frame and shows `text` of what the value `shown` makes, rendering the words
/// again only when that changes, so a value never reruns SwiftUI's update and
/// a count whose words stay the same formats nothing. The line is in the
/// detail text, in secondary text.
struct IosFollowingText<Value: Sendable & Equatable, Shown: Equatable>:
    UIViewRepresentable
{
    private let source: LatestSource<Value>
    private let shown: (Value?) -> Shown
    private let text: (Shown, Locale) -> String

    init(
        source: LatestSource<Value>,
        shown: @escaping (Value?) -> Shown,
        text: @escaping (Shown, Locale) -> String
    ) {
        self.source = source
        self.shown = shown
        self.text = text
    }

    func makeUIView(context _: Context) -> IosFollowingTextView<Value, Shown> {
        IosFollowingTextView(shown: shown, text: text)
    }

    func updateUIView(
        _ view: IosFollowingTextView<Value, Shown>,
        context _: Context
    ) {
        view.describe(shown: shown, text: text)
        view.follow(source)
    }

    static func dismantleUIView(
        _ view: IosFollowingTextView<Value, Shown>,
        coordinator _: ()
    ) {
        view.stop()
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView view: IosFollowingTextView<Value, Shown>,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: view.lineHeight
        )
    }
}

/// The label of an `IosFollowingText`, set from its stream by
/// `FrameFollowing`.
final class IosFollowingTextView<Value: Sendable & Equatable, Shown: Equatable>:
    UIView
{
    private let label = UILabel()
    private var shown: (Value?) -> Shown
    private var text: ShownText<Shown>
    private lazy var following = FrameFollowing<Value>(view: self) {
        [weak self] value in
        guard let self else { return }
        let words = text.text(for: shown(value))
        if label.text != words {
            label.text = words
        }
    }

    /// How the label words a value: `text` of what `shown` makes of it.
    func describe(
        shown: @escaping (Value?) -> Shown,
        text: @escaping (Shown, Locale) -> String
    ) {
        self.shown = shown
        self.text = ShownText(render: text)
    }

    /// The height of one line of the label's font.
    var lineHeight: CGFloat {
        label.font.lineHeight.rounded(.up)
    }

    init(
        shown: @escaping (Value?) -> Shown,
        text: @escaping (Shown, Locale) -> String
    ) {
        self.shown = shown
        self.text = ShownText(render: text)
        super.init(frame: .zero)
        label.font = ThemeText.detail.uiFont
        label.textColor = UIColor(Theme.textSecondary)
        label.adjustsFontForContentSizeCategory = true
        label.textAlignment = .natural
        label.lineBreakMode = .byTruncatingTail
        // The label is the text VoiceOver reads, as for any text.
        label.isAccessibilityElement = true
        label.accessibilityTraits = [.staticText, .updatesFrequently]
        addSubview(label)
        isAccessibilityElement = false
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// Follow `source`, showing at once what it holds.
    func follow(_ source: LatestSource<Value>) {
        following.follow(source)
    }

    func stop() {
        following.stop()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        label.frame = bounds
    }
}
