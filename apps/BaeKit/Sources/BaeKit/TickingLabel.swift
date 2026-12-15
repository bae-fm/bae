#if canImport(AppKit)
    import AppKit
    import OSLog

    private let tickingLabelLogger = Logger.bae("TickingLabel")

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
            // The inset is the cell's, so it comes before what the label
            // sets on its cell.
            if horizontalInset > 0 {
                let inset = InsetTextFieldCell(textCell: "")
                inset.insets = NSSize(width: horizontalInset, height: 0)
                cell = inset
            }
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

        /// Takes the size the font and the width give. A label that lost its
        /// font keeps the size it had, and reports the bug.
        private func resize() {
            guard let font else {
                tickingLabelLogger.reportBug(
                    operation: "Size a ticking label",
                    detail: "the label has no font",
                    to: nil
                )
                return
            }
            let height =
                switch self.height {
                case .text: (font.ascender - font.descender).rounded()
                case .line: ceil(font.ascender - font.descender + font.leading)
                }
            let width: CGFloat
            switch self.width {
            case .widest(let text):
                let textWidth = (text as NSString)
                    .size(withAttributes: [.font: font])
                    .width
                width = ceil(textWidth) + 2 * horizontalInset
            case .layout:
                width = NSView.noIntrinsicMetric
            }
            fixedSize = NSSize(width: width, height: height)
            if width != NSView.noIntrinsicMetric {
                // A stack gives a label of its own width that width, never
                // more or less.
                setContentHuggingPriority(.required, for: .horizontal)
                setContentCompressionResistancePriority(
                    .required,
                    for: .horizontal
                )
            }
            resizing = true
            invalidateIntrinsicContentSize()
            resizing = false
        }
    }
#endif
