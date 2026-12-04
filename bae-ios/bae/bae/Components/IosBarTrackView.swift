import BaeKit
import SwiftUI
import UIKit

/// A bar's track and its fill in the accent, as UIKit draws it for the views
/// that set it from a fast stream on each display frame: the fill covers
/// `share` of the track (0 to 1), or moves across it while `share` is nil.
/// The track is UIKit's progress view, which VoiceOver reads as a progress
/// bar, with the board's track and fill drawn in place of UIKit's. The fill
/// is a layer with only a color and corner radius, which the render server
/// draws, so a new share changes its width and runs no view layout.
final class IosBarTrackView: UIProgressView {
    let thickness: CGFloat
    private let fill = CALayer()
    /// The moving fill's share of the track, how long it takes to cross,
    /// and where it stays with Reduce Motion on, as the board draws them.
    private static var movingWidth: CGFloat { 0.3 }
    private static var movingDuration: CFTimeInterval { 1.4 }
    private static var stillStart: CGFloat { 0.38 }
    private static var movingKey: String { "moving" }

    /// The fill's share of the track: nil moves the fill across it.
    var share: Double? {
        didSet {
            guard share != oldValue else { return }
            layOutFill()
        }
    }

    /// The track's own box: UIKit frames a progress view taller than the
    /// track it draws.
    override var accessibilityFrame: CGRect {
        get { UIAccessibility.convertToScreenCoordinates(bounds, in: self) }
        set { super.accessibilityFrame = newValue }
    }

    /// The share done, as VoiceOver reads it; none while the fill moves.
    override var accessibilityValue: String? {
        get {
            share?.formatted(.percent.precision(.fractionLength(0)))
        }
        set { super.accessibilityValue = newValue }
    }

    var accent: UIColor = .clear {
        didSet { colorFill() }
    }

    /// A track `thickness` points high in `track`'s colour, its ends rounded
    /// when `rounded`.
    init(thickness: CGFloat, rounded: Bool = true, track: Color = Theme.hairline) {
        self.thickness = thickness
        super.init(frame: .zero)
        trackTintColor = .clear
        progressTintColor = .clear
        backgroundColor = UIColor(track)
        clipsToBounds = true
        if rounded {
            layer.cornerRadius = ThemeRadius.bar
            fill.cornerRadius = ThemeRadius.bar
        }
        layer.addSublayer(fill)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        layOutFill()
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        layOutFill()
    }

    /// The accent, which the view's container sets again for each color
    /// scheme.
    private func colorFill() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        fill.backgroundColor = accent.resolvedColor(with: traitCollection).cgColor
        CATransaction.commit()
    }

    /// Fill the track to its share, or move a fill across it while it has
    /// none.
    private func layOutFill() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        defer { CATransaction.commit() }
        let width = bounds.width
        let height = bounds.height
        if let share {
            fill.removeAnimation(forKey: Self.movingKey)
            fill.frame = CGRect(x: 0, y: 0, width: width * share, height: height)
            return
        }
        let moving = width * Self.movingWidth
        fill.frame = CGRect(x: 0, y: 0, width: moving, height: height)
        if UIAccessibility.isReduceMotionEnabled {
            fill.removeAnimation(forKey: Self.movingKey)
            fill.position.x = width * Self.stillStart + moving / 2
            return
        }
        let animation = CABasicAnimation(keyPath: "position.x")
        animation.fromValue = -moving / 2
        animation.toValue = width + moving / 2
        animation.duration = Self.movingDuration
        animation.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
        animation.repeatCount = .infinity
        fill.add(animation, forKey: Self.movingKey)
    }
}
