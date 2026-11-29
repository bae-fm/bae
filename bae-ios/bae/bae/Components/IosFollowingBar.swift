import BaeKit
import SwiftUI
import UIKit

/// A bar that follows one key of a fast stream: SwiftUI places it once, and a
/// UIKit view reads the key's latest value on each display frame, filling the
/// track to the value's `share`, so a value never reruns SwiftUI's update.
/// With no `source`, or a share of nil, the fill moves across the track.
struct IosFollowingBar<Value: Sendable & Equatable>: UIViewRepresentable {
    private let source: LatestSource<Value>?
    private let share: (Value?) -> Double?
    private let thickness: CGFloat
    private let isRounded: Bool

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme

    init(
        source: LatestSource<Value>?,
        thickness: CGFloat,
        rounded: Bool = true,
        share: @escaping (Value?) -> Double?
    ) {
        self.source = source
        self.thickness = thickness
        self.isRounded = rounded
        self.share = share
    }

    func makeUIView(context _: Context) -> IosFollowingBarView<Value> {
        IosFollowingBarView(thickness: thickness, rounded: isRounded)
    }

    func updateUIView(_ view: IosFollowingBarView<Value>, context _: Context) {
        view.track.accent = UIColor(accent.color(in: colorScheme))
        view.share = share
        view.follow(source)
    }

    static func dismantleUIView(
        _ view: IosFollowingBarView<Value>,
        coordinator _: ()
    ) {
        view.follow(nil)
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        uiView _: IosFollowingBarView<Value>,
        context _: Context
    ) -> CGSize? {
        CGSize(
            width: proposal.replacingUnspecifiedDimensions().width,
            height: thickness
        )
    }
}

/// The track of an `IosFollowingBar`, set from its stream by
/// `FrameFollowing`.
final class IosFollowingBarView<Value: Sendable & Equatable>: UIView {
    let track: IosBarTrackView
    var share: (Value?) -> Double? = { _ in nil }
    private lazy var following = FrameFollowing<Value>(view: self) {
        [weak self] value in
        guard let self else { return }
        track.share = share(value)
    }

    init(thickness: CGFloat, rounded: Bool) {
        track = IosBarTrackView(thickness: thickness, rounded: rounded)
        super.init(frame: .zero)
        addSubview(track)
        isAccessibilityElement = false
        track.isAccessibilityElement = false
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// Follow `source`, showing at once what it holds; with none, the fill
    /// moves across the track.
    func follow(_ source: LatestSource<Value>?) {
        guard let source else {
            following.stop()
            track.share = nil
            return
        }
        following.follow(source)
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        track.frame = bounds
    }
}
