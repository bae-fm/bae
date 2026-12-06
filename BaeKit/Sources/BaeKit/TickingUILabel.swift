#if canImport(UIKit)
    import UIKit

    extension UIFont {
        /// This font with digits as wide as each other, which a label that ticks
        /// needs so its text keeps its width as the digits change.
        public var monospacedDigits: UIFont {
            UIFont(
                descriptor: fontDescriptor.addingAttributes([
                    .featureSettings: [
                        [
                            UIFontDescriptor.FeatureKey.type:
                                kNumberSpacingType,
                            UIFontDescriptor.FeatureKey.selector:
                                kMonospacedNumbersSelector,
                        ]
                    ]
                ]),
                size: 0
            )
        }
    }

    /// A label whose text changes over time while nothing else on screen does (a
    /// playback clock, a transfer's progress): its intrinsic size comes from its
    /// font alone, so a new text redraws the label and lays nothing out. UIKit's
    /// own label invalidates its intrinsic size whenever its text is set, which
    /// asks its superview to lay out again. The label's width comes from its
    /// frame or constraints.
    ///
    /// Give it a font with monospaced digits (`UIFont.monospacedDigits`). Every
    /// label that ticks is one of these.
    open class TickingUILabel: UILabel {
        private var fixedSize = CGSize.zero
        private var resizing = false

        public init() {
            super.init(frame: .zero)
            resize()
        }

        @available(*, unavailable)
        public required init?(coder _: NSCoder) {
            fatalError()
        }

        override open var font: UIFont! {
            didSet { resize() }
        }

        /// Show `text`, writing the label only when it shows something else.
        public func show(_ text: String) {
            if self.text != text {
                self.text = text
            }
        }

        override open var intrinsicContentSize: CGSize { fixedSize }

        /// A new text changes nothing about the label's size, so only the label
        /// itself asks for this, when its font changes.
        override open func invalidateIntrinsicContentSize() {
            if resizing {
                super.invalidateIntrinsicContentSize()
            }
        }

        private func resize() {
            fixedSize = CGSize(
                width: UIView.noIntrinsicMetric,
                height: font.lineHeight.rounded(.up)
            )
            resizing = true
            invalidateIntrinsicContentSize()
            resizing = false
        }
    }
#endif
