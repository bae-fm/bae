#if canImport(UIKit)
    import UIKit

    /// A label whose text changes over time while nothing else on screen does (a
    /// playback clock, a transfer's progress): its intrinsic size comes from the
    /// widest text it can show, so a new text redraws the label and lays nothing
    /// out. UIKit's own label invalidates its intrinsic size whenever its text is
    /// set, which asks its superview to lay out again.
    ///
    /// Give it a font with monospaced digits, so the widest text is as wide as
    /// any other of its length. Every label that ticks is one of these.
    open class TickingUILabel: UILabel {
        /// How a label's width comes about.
        public enum Width {
            /// The width of the widest text the label can show.
            case widest(String)
            /// A width that the label's frame or constraints give: the label asks
            /// for none.
            case layout
        }

        /// The width, which changes only when what the label can show does.
        public var width: Width {
            didSet { resize() }
        }

        private var fixedSize = CGSize.zero
        private var resizing = false

        public init(width: Width) {
            self.width = width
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
        /// itself asks for this, when its width or font changes.
        override open func invalidateIntrinsicContentSize() {
            if resizing {
                super.invalidateIntrinsicContentSize()
            }
        }

        private func resize() {
            guard let font else { return }
            let height = font.lineHeight.rounded(.up)
            switch width {
            case .widest(let text):
                let size = (text as NSString)
                    .size(withAttributes: [.font: font])
                fixedSize = CGSize(width: ceil(size.width), height: height)
                setContentHuggingPriority(.required, for: .horizontal)
                setContentCompressionResistancePriority(
                    .required,
                    for: .horizontal
                )
            case .layout:
                fixedSize = CGSize(
                    width: UIView.noIntrinsicMetric,
                    height: height
                )
            }
            resizing = true
            invalidateIntrinsicContentSize()
            resizing = false
        }
    }
#endif
