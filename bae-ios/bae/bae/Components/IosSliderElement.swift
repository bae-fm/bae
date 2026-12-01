import SwiftUI
import UIKit

/// The slider VoiceOver and the shots read for a line that draws its own
/// track and takes its own touches: a system slider with nothing drawn that
/// takes no touches, laid over the line. It says its `label` and its share
/// (`value`, 0 to 1) as a whole number, and VoiceOver's adjust runs
/// `onIncrement` and `onDecrement`.
final class IosSliderElementView: UISlider {
    var onIncrement: () -> Void = {}
    var onDecrement: () -> Void = {}

    init(label: String) {
        super.init(frame: .zero)
        minimumValue = 0
        maximumValue = 1
        minimumTrackTintColor = .clear
        maximumTrackTintColor = .clear
        setThumbImage(UIImage(), for: .normal)
        accessibilityLabel = label
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    /// The line under it takes every touch.
    override func point(inside _: CGPoint, with _: UIEvent?) -> Bool {
        false
    }

    override var accessibilityValue: String? {
        get { String(Int((value * 100).rounded())) }
        set {}
    }

    override func accessibilityIncrement() {
        onIncrement()
    }

    override func accessibilityDecrement() {
        onDecrement()
    }
}

/// `IosSliderElementView` for a SwiftUI line.
struct IosSliderElement: UIViewRepresentable {
    let label: String
    let value: Float
    let onIncrement: () -> Void
    let onDecrement: () -> Void

    func makeUIView(context _: Context) -> IosSliderElementView {
        IosSliderElementView(label: label)
    }

    func updateUIView(_ view: IosSliderElementView, context _: Context) {
        view.value = value
        view.onIncrement = onIncrement
        view.onDecrement = onDecrement
    }
}
