import AppKit
import BaeKit
import SwiftUI

/// A row of a table the person browses, such as the import list or the
/// Storage Manager. It marks its selection the way every list the person
/// browses does: the accent's tint behind the row, its text and glyphs
/// keeping their own colours. AppKit's own selection fills the row with the
/// system accent, which is not the app's, and turns the row's text white.
public final class BrowsedTableRowView: NSTableRowView {
    private let tint: NSColor
    private let alternate: Bool
    private let roundsSelection: Bool

    /// A row whose selection is `accent`'s tint. Odd `stripedRow` indexes
    /// use the hover tint. `roundsSelection` draws the selection as the
    /// row's own rounded shape, as a table in a full-width style needs.
    public init(
        accent: AccentChoice,
        stripedRow: Int? = nil,
        roundsSelection: Bool = false
    ) {
        self.roundsSelection = roundsSelection
        alternate = stripedRow.map { $0 % 2 == 1 } == true
        tint = accent.appKitColor.withAlphaComponent(ThemeOpacity.tint)
        super.init(frame: .zero)
    }

    @available(*, unavailable)
    public required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    public override func drawBackground(in dirtyRect: NSRect) {
        guard alternate else { return }
        NSColor(Theme.hover).setFill()
        NSBezierPath(
            roundedRect: bounds,
            xRadius: ThemeRadius.chip,
            yRadius: ThemeRadius.chip
        )
        .fill()
    }

    /// AppKit's own selection, its shape kept and its colour replaced by
    /// the tint: the shape follows the table's style, inset and rounded in
    /// an inset table, and joins neighbouring selected rows.
    public override func drawSelection(in dirtyRect: NSRect) {
        if roundsSelection {
            tint.setFill()
            NSBezierPath(
                roundedRect: bounds,
                xRadius: ThemeRadius.chip,
                yRadius: ThemeRadius.chip
            )
            .fill()
            return
        }
        guard let context = NSGraphicsContext.current?.cgContext else {
            return
        }
        context.beginTransparencyLayer(auxiliaryInfo: nil)
        super.drawSelection(in: dirtyRect)
        tint.setFill()
        bounds.fill(using: .sourceIn)
        context.endTransparencyLayer()
    }

    /// The tint lies behind the row's own colours, so its cells draw as on
    /// any other row.
    public override var interiorBackgroundStyle: NSView.BackgroundStyle {
        .normal
    }
}
