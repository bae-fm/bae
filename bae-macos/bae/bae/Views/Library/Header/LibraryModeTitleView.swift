import AppKit
import BaeKit
import SwiftUI

/// The words of the library's heading: the view's name with a chevron after
/// it, drawn at the size the heading's collapse gives, from the display role
/// at full size to the title role once collapsed. The heading sets the
/// collapse in its own layout pass (`LibraryHeadingNSView`), so a scroll that
/// collapses the heading changes no SwiftUI view.
final class LibraryModeTitleView: NSView {
    /// The chevron's size at full size and collapsed; its lift towards the cap
    /// height is a fraction of the name's size.
    nonisolated private static let chevronFull: CGFloat = 15
    nonisolated private static let chevronCollapsed: CGFloat = 8
    nonisolated private static let chevronLift: CGFloat = 0.23

    override var isFlipped: Bool { true }

    /// The view's name.
    var name = "" {
        didSet {
            guard name != oldValue else { return }
            needsDisplay = true
            onResize()
        }
    }
    /// 0 at full size, 1 collapsed.
    var collapse: CGFloat = 0 {
        didSet {
            if collapse != oldValue { needsDisplay = true }
        }
    }
    /// The colours of the name and the chevron, which the button that holds
    /// the words gives from its environment before they first draw.
    var colors: Colors? {
        didSet { needsDisplay = true }
    }
    /// Runs when the name changes, which changes the words' size.
    var onResize: () -> Void = {}

    /// The words' box at `collapse`, as SwiftUI lays out a line of text: as
    /// wide as the words and as tall as the name's font's line, in whole
    /// pixels at `scale`, or as they are with no window.
    func size(collapse: CGFloat, scale: CGFloat?) -> CGSize {
        let line = Line(collapse: collapse, scale: scale)
        let width = text(line, colors: nil).size().width
        return CGSize(
            width: Line.pixels(width, scale, .up),
            height: line.ascent + line.descent
        )
    }

    /// How far below the box's top the name's baseline stands at `collapse`.
    func baseline(collapse: CGFloat, scale: CGFloat?) -> CGFloat {
        Line(collapse: collapse, scale: scale).ascent
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let colors else {
            preconditionFailure("the heading's words draw with no colours")
        }
        let line = Line(collapse: collapse, scale: window?.backingScaleFactor)
        text(line, colors: colors)
            .draw(
                with: CGRect(
                    x: 0,
                    y: line.ascent,
                    width: bounds.width,
                    height: 0
                ),
                options: [],
                context: nil
            )
    }

    /// The name and the chevron as one line, in `colors`, or uncoloured to
    /// be measured. The space between them is in the system font at its
    /// regular size, SwiftUI's default font.
    private func text(_ line: Line, colors: Colors?) -> NSAttributedString {
        var nameAttributes: [NSAttributedString.Key: Any] = [
            .font: line.font,
            .kern: line.tracking,
        ]
        nameAttributes[.foregroundColor] = colors?.name
        let text = NSMutableAttributedString(
            string: name,
            attributes: nameAttributes
        )
        text.append(
            NSAttributedString(
                string: " ",
                attributes: [
                    .font: NSFont.systemFont(ofSize: NSFont.systemFontSize)
                ]
            )
        )
        var symbol = NSImage.SymbolConfiguration(
            pointSize: line.chevron,
            weight: .bold
        )
        if let colors {
            symbol = symbol.applying(.init(paletteColors: [colors.chevron]))
        }
        guard
            let image = NSImage(
                systemSymbolName: "chevron.down",
                accessibilityDescription: nil
            )?
            .withSymbolConfiguration(symbol)
        else {
            preconditionFailure("the system has no chevron.down symbol")
        }
        let chevron = NSTextAttachment()
        chevron.image = image
        let mark = NSMutableAttributedString(attachment: chevron)
        // Centred on the name's cap height.
        mark.addAttribute(
            .baselineOffset,
            value: line.size * Self.chevronLift,
            range: NSRange(location: 0, length: mark.length)
        )
        text.append(mark)
        return text
    }

    /// The colours of the words.
    struct Colors: Equatable {
        let name: NSColor
        let chevron: NSColor
    }

    /// The name's font and measures at a collapse, each from the display
    /// role at full size to the title role once collapsed.
    private struct Line {
        let size: CGFloat
        let tracking: CGFloat
        let chevron: CGFloat
        let font: NSFont
        /// The font's ascent and descent in whole pixels, as SwiftUI lays
        /// out a line, or as they are with no window.
        let ascent: CGFloat
        let descent: CGFloat

        init(collapse: CGFloat, scale: CGFloat?) {
            func between(_ full: CGFloat, _ collapsed: CGFloat) -> CGFloat {
                full + (collapsed - full) * collapse
            }
            size = between(
                ThemeText.display.macOSSize,
                ThemeText.title.macOSSize
            )
            tracking = between(
                ThemeText.display.macOSTracking,
                ThemeText.title.macOSTracking
            )
            chevron = between(
                LibraryModeTitleView.chevronFull,
                LibraryModeTitleView.chevronCollapsed
            )
            font = .systemFont(
                ofSize: size,
                weight: ThemeText.display.platformWeight
            )
            ascent = Self.pixels(font.ascender, scale, .toNearestOrAwayFromZero)
            descent = Self.pixels(
                -font.descender,
                scale,
                .toNearestOrAwayFromZero
            )
        }

        /// `value` rounded by `rule` to whole pixels at `scale`; as it is
        /// with no window, which has no pixels.
        static func pixels(
            _ value: CGFloat,
            _ scale: CGFloat?,
            _ rule: FloatingPointRoundingRule
        ) -> CGFloat {
            guard let scale else { return value }
            return (value * scale).rounded(rule) / scale
        }
    }
}

/// The heading's words as the label of the view-name button, filling the
/// size the heading gives the button.
struct LibraryModeTitle: NSViewRepresentable {
    let view: LibraryModeTitleView
    let name: String

    func makeNSView(context: Context) -> LibraryModeTitleView {
        view
    }

    func updateNSView(_ view: LibraryModeTitleView, context: Context) {
        view.name = name
        let colors = LibraryModeTitleView.Colors(
            name: NSColor(
                Color(Theme.textPrimary.resolve(in: context.environment))
            ),
            chevron: NSColor(
                Color(Theme.textSecondary.resolve(in: context.environment))
            )
        )
        if view.colors != colors {
            view.colors = colors
        }
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView: LibraryModeTitleView,
        context: Context
    ) -> CGSize? {
        CGSize(width: proposal.width ?? 0, height: proposal.height ?? 0)
    }
}
