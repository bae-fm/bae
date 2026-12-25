import AppKit
import BaeKit
import SwiftUI

/// `EditedInsetTextFieldCell` for a secure field.
final class InsetSecureTextFieldCell: NSSecureTextFieldCell, InsetCell,
    EditedCell
{
    var insets = NSSize.zero
    var accent: AccentChoice
    let bugReporter: (any BridgeBugReporter)?

    init(accent: AccentChoice, bugReporter: (any BridgeBugReporter)?) {
        self.accent = accent
        self.bugReporter = bugReporter
        super.init(textCell: "")
    }

    @available(*, unavailable)
    required init(coder _: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func copy(with zone: NSZone? = nil) -> Any {
        retainingReporter(for: super.copy(with: zone))
    }

    override func setUpFieldEditorAttributes(_ textObj: NSText) -> NSText {
        colouringSelection(of: super.setUpFieldEditorAttributes(textObj))
    }

    override func setAccessibilityValue(_ accessibilityValue: Any?) {
        typeAccessibilityValue(accessibilityValue)
    }

    override func drawInterior(
        withFrame cellFrame: NSRect,
        in controlView: NSView
    ) {
        super
            .drawInterior(
                withFrame: inset(cellFrame, in: controlView),
                in: controlView
            )
    }

    override func edit(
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

    override func select(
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

extension NSTextField {
    /// Makes the field the editor of a boxed field: no bezel, background or
    /// ring of its own, one line, its text inset by the cell, which
    /// the chrome around it pads.
    public func useAsBoxedEditor(cell: any EditedCell) {
        useEditedCell(cell)
        isBordered = false
        isBezeled = false
        drawsBackground = false
        focusRingType = .none
        cell.isScrollable = true
        cell.wraps = false
        // A value too long for the field ends in "…" while nobody edits it;
        // typing scrolls it. Set after `isScrollable`, which sets its own.
        lineBreakMode = .byTruncatingTail
    }

    /// Lets the field take input, or turns it off without AppKit's dimming: a
    /// field that is off refuses the keyboard and tells assistive technology
    /// that it is off. The view that turns it off dims it.
    public func setTakesInput(_ takesInput: Bool) {
        refusesFirstResponder = !takesInput
        setAccessibilityEnabled(takesInput)
        // The cell is what a screen reader sees of the field.
        cell?.setAccessibilityEnabled(takesInput)
    }

    /// Puts the field's text and placeholder at the edge where the window's
    /// layout starts, which is the right one in the Arabic and Hebrew
    /// translations. The text still reads in its first letter's direction.
    public func startText(in direction: LayoutDirection) {
        alignment = direction == .rightToLeft ? .right : .left
    }

    /// The placeholder in the tertiary colour, in `font` with its letters
    /// spaced by `tracking`.
    public func setBoxedPlaceholder(
        _ placeholder: String,
        font: NSFont,
        tracking: CGFloat = 0
    ) {
        let paragraph = NSMutableParagraphStyle()
        paragraph.alignment = alignment
        placeholderAttributedString = NSAttributedString(
            string: placeholder,
            attributes: [
                .font: font,
                .kern: tracking,
                .foregroundColor: NSColor(Theme.textTertiary),
                .paragraphStyle: paragraph,
            ]
        )
    }
}
