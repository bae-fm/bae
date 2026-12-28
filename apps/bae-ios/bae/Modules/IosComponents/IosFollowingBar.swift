import BaeKit
import BaeKitStore
import SwiftUI
import UIKit

/// A bar that follows one key of a fast stream: SwiftUI places it once, and
/// the stream hands a UIKit view each new value of the key, up to four a
/// second, whose fill glides to the value's `share`, so a value never reruns
/// SwiftUI's update.
/// With no `source` the bar shows the share of no value, and a share of nil
/// moves the fill across the track. A
/// bar with a `name` is a progress bar to VoiceOver, named by it; one with
/// none is decoration.
struct IosFollowingBar<Value: Sendable & Equatable>: UIViewRepresentable {
    private let source: LatestSource<Value>?
    private let share: (Value?) -> Double?
    private let thickness: CGFloat
    private let name: String?

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow

    init(
        source: LatestSource<Value>?,
        thickness: CGFloat,
        name: String? = nil,
        share: @escaping (Value?) -> Double?
    ) {
        self.name = name
        self.source = source
        self.thickness = thickness
        self.share = share
    }

    func makeUIView(context _: Context) -> IosFollowingBarView<Value> {
        IosFollowingBarView(thickness: thickness)
    }

    func updateUIView(_ view: IosFollowingBarView<Value>, context _: Context) {
        view.track.accent = UIColor(accent.color(in: colorScheme))
        view.track.holdsStill = clockNow != nil
        view.share = share
        view.name = name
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

/// The track of an `IosFollowingBar`, which `ValueFollowing` hands each value
/// of its stream.
final class IosFollowingBarView<Value: Sendable & Equatable>: UIView {
    let track: IosBarTrackView
    var share: (Value?) -> Double? = { _ in nil }
    /// What VoiceOver names the bar; nil leaves the track out of its reading.
    var name: String? {
        didSet {
            track.isAccessibilityElement = name != nil
            track.accessibilityLabel = name
        }
    }
    private lazy var following = ValueFollowing<Value> {
        [weak self] value, arrival in
        guard let self else { return }
        track.show(share: share(value), arrival: arrival)
    }

    init(thickness: CGFloat) {
        track = IosBarTrackView(thickness: thickness)
        super.init(frame: .zero)
        addSubview(track)
        isAccessibilityElement = false
        track.isAccessibilityElement = false
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// Follow `source`, showing at once what it holds; with none, the bar
    /// shows the share of no value, moving across the track when that is nil.
    func follow(_ source: LatestSource<Value>?) {
        guard let source else {
            following.stop()
            track.share = share(nil)
            return
        }
        following.follow(source)
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        track.frame = bounds
    }
}
