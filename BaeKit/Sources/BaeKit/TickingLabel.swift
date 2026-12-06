#if canImport(AppKit)
    import AppKit

    /// A label whose text changes over time while nothing else on screen does (a
    /// playback clock, a transfer's speed): its intrinsic size comes from the
    /// widest text it can show, so a new text redraws the label and invalidates
    /// no layout. AppKit's own label invalidates its intrinsic size whenever its
    /// text is set, which runs constraint layout up the window, through every
    /// SwiftUI view the label sits in.
    ///
    /// Give it a font with monospaced digits, so the widest text is as wide as
    /// any other of its length. Every label that ticks is one of these.
    open class TickingLabel: NSTextField {
        /// How a label's width comes about.
        public enum Width {
            /// The width of the widest text the label can show.
            case widest(String)
            /// The width in points that the board draws the label in.
            case points(CGFloat)
            /// A width that the label's constraints give: the label asks for none.
            case layout
        }

        /// How a label's height comes about.
        public enum Height {
            /// The text's own height, as the design draws a label.
            case text
            /// The height of a line of the font, with its leading, as an AppKit
            /// label's box takes it.
            case line
        }

        /// The height, which is the font's.
        public let height: Height

        /// The width, which changes only when what the label can show does.
        public var width: Width {
            didSet { resize() }
        }

        /// The space between the label's edges and its text, on each side.
        public let horizontalInset: CGFloat

        private var fixedSize = NSSize.zero
        private var resizing = false

        public init(
            font: NSFont,
            color: NSColor,
            alignment: NSTextAlignment,
            width: Width,
            height: Height = .text,
            horizontalInset: CGFloat = 0
        ) {
            self.width = width
            self.height = height
            self.horizontalInset = horizontalInset
            super.init(frame: .zero)
            isEditable = false
            isSelectable = false
            isBordered = false
            drawsBackground = false
            lineBreakMode = .byTruncatingTail
            self.font = font
            textColor = color
            self.alignment = alignment
            translatesAutoresizingMaskIntoConstraints = false
            resize()
        }

        @available(*, unavailable)
        public required init?(coder _: NSCoder) {
            fatalError()
        }

        override open var font: NSFont? {
            didSet { resize() }
        }

        /// Show `text`, writing the label only when it shows something else.
        public func show(_ text: String) {
            if stringValue != text {
                stringValue = text
            }
        }

        override open var intrinsicContentSize: NSSize { fixedSize }

        /// A new text changes nothing about the label's size, so only the label
        /// itself asks for this, when its width or font changes.
        override open func invalidateIntrinsicContentSize() {
            if resizing {
                super.invalidateIntrinsicContentSize()
            }
        }

        private func resize() {
            guard let font else {
                preconditionFailure("A ticking label always has a font")
            }
            let height =
                switch self.height {
                case .text: (font.ascender - font.descender).rounded()
                case .line: ceil(font.ascender - font.descender + font.leading)
                }
            switch width {
            case .widest(let text):
                let textWidth = (text as NSString)
                    .size(withAttributes: [.font: font])
                    .width
                fixedSize = NSSize(
                    width: ceil(textWidth) + 2 * horizontalInset,
                    height: height
                )
                // A stack gives the label its width, never more or less.
                setContentHuggingPriority(.required, for: .horizontal)
                setContentCompressionResistancePriority(
                    .required,
                    for: .horizontal
                )
            case .points(let points):
                fixedSize = NSSize(width: points, height: height)
                setContentHuggingPriority(.required, for: .horizontal)
                setContentCompressionResistancePriority(
                    .required,
                    for: .horizontal
                )
            case .layout:
                fixedSize = NSSize(
                    width: NSView.noIntrinsicMetric,
                    height: height
                )
            }
            resizing = true
            invalidateIntrinsicContentSize()
            resizing = false
        }
    }
#endif
