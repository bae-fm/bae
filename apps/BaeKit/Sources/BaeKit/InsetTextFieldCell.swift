#if canImport(AppKit)
    import AppKit
    import OSLog

    private let insetCellLogger = Logger.bae("InsetCell")

    /// A text field cell whose text sits inside the field's bounds by `insets`,
    /// so the field itself spans its whole chrome: its accessibility frame, its
    /// click area and its I-beam cover the padding too.
    public protocol InsetCell: NSTextFieldCell {
        var insets: NSSize { get set }
        /// The fill behind the text selected while the cell's text is edited;
        /// `nil` for a cell that is never edited.
        var selectionColor: NSColor? { get set }
    }

    extension InsetCell {
        /// Puts `selectionColor` behind the selection of the field editor
        /// `editor`, which AppKit sets to the Mac's accent each time it sets
        /// the editor up. An edited cell with no colour, or an editor with no
        /// selection to colour, keeps the editor as it is and reports the bug.
        public func colouringSelection(of editor: NSText) -> NSText {
            guard let selectionColor, let textView = editor as? NSTextView
            else {
                insetCellLogger.reportBug(
                    operation: "Colour a field's selection",
                    detail: selectionColor == nil
                        ? "the edited cell has no selection colour"
                        : "the field editor is a \(Swift.type(of: editor))",
                    to: nil
                )
                return editor
            }
            textView.selectedTextAttributes = [
                .backgroundColor: selectionColor
            ]
            return editor
        }

        /// The frame to draw in so the text sits `insets` inside the field. The
        /// cell adds no inset of its own to it.
        ///
        /// SwiftUI's `Text` seats the font's line at the bottom of the
        /// whole-point height it lays out, and the cell draws the line at the top
        /// of that height, so the frame moves down on screen by the difference,
        /// rounded to a whole point: a shift of 0.09 points moved the title's
        /// ink by half a point, which the board does not have.
        ///
        /// With no vertical inset, a frame as tall as the line is the frame of
        /// that `Text`, and the cell draws in it as it is. A taller frame is a
        /// box of one line, and the line sits in its middle. The cell draws its
        /// line a point below where `Text` draws it in the same frame, so the
        /// cell's frame starts a point above the middle.
        public func inset(_ rect: NSRect, in view: NSView) -> NSRect {
            var inset = rect.insetBy(dx: insets.width, dy: insets.height)
            if let font {
                let line = font.ascender - font.descender + font.leading
                var down = (line.rounded(.up) - line).rounded()
                let spare = inset.height - line.rounded(.up)
                if insets.height == 0, spare >= 0 {
                    down = spare > 0 ? down + spare / 2 - 1 : 0
                    inset.size.height -= spare
                }
                inset.origin.y += view.isFlipped ? down : -down
            }
            return inset
        }
    }

    public final class InsetTextFieldCell: NSTextFieldCell, InsetCell {
        public var insets = NSSize.zero
        public var selectionColor: NSColor?

        public override func setUpFieldEditorAttributes(
            _ textObj: NSText
        ) -> NSText {
            colouringSelection(of: super.setUpFieldEditorAttributes(textObj))
        }

        public override func drawInterior(
            withFrame cellFrame: NSRect,
            in controlView: NSView
        ) {
            super
                .drawInterior(
                    withFrame: inset(cellFrame, in: controlView),
                    in: controlView
                )
        }

        public override func edit(
            withFrame rect: NSRect,
            in controlView: NSView,
            editor textObj: NSText,
            delegate: Any?,
            event: NSEvent?
        ) {
            super
                .edit(
                    withFrame: inset(rect, in: controlView),
                    in: controlView,
                    editor: textObj,
                    delegate: delegate,
                    event: event
                )
        }

        public override func select(
            withFrame rect: NSRect,
            in controlView: NSView,
            editor textObj: NSText,
            delegate: Any?,
            start selStart: Int,
            length selLength: Int
        ) {
            super
                .select(
                    withFrame: inset(rect, in: controlView),
                    in: controlView,
                    editor: textObj,
                    delegate: delegate,
                    start: selStart,
                    length: selLength
                )
        }
    }
#endif
