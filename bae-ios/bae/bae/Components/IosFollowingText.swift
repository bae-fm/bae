import BaeKit
import SwiftUI
import UIKit

/// One line of words that follows one key of a fast stream: SwiftUI places
/// it once, and a UIKit label reads the key's latest value on each display
/// frame and shows `text` of it, so a value never reruns SwiftUI's update.
/// The line is in the detail text, in secondary text.
struct IosFollowingText<Value: Sendable & Equatable>: UIViewRepresentable {
    private let source: LatestSource<Value>
    private let text: (Value?) -> String

    init(source: LatestSource<Value>, text: @escaping (Value?) -> String) {
        self.source = source
        self.text = text
    }

    func makeUIView(context _: Context) -> IosFollowingTextView<Value> {
        IosFollowingTextView()
    }

    func updateUIView(_ view: IosFollowingTextView<Value>, context _: Context) {
        view.text = text
        view.follow(source)
    }

    static func dismantleUIView(
        _ view: IosFollowingTextView<Value>,
        coordinator _: ()
    ) {
        view.stop()
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView view: IosFollowingTextView<Value>,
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
final class IosFollowingTextView<Value: Sendable & Equatable>: UIView {
    private let label = UILabel()
    var text: (Value?) -> String = { _ in "" }
    private lazy var following = FrameFollowing<Value>(view: self) {
        [weak self] value in
        guard let self else { return }
        let words = text(value)
        if label.text != words {
            label.text = words
        }
    }

    /// The height of one line of the label's font.
    var lineHeight: CGFloat {
        label.font.lineHeight.rounded(.up)
    }

    init() {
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
