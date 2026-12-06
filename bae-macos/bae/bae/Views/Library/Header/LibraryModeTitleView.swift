import AppKit
import BaeKit
import SwiftUI

/// The words of the library's heading: the view's name with a chevron after
/// it, at the size the heading's collapse gives, from the display role at
/// full size to the title role once collapsed. The heading keeps one and sets
/// its collapse in its own layout pass (`LibraryHeadingNSView`), so a scroll
/// that collapses the heading changes no SwiftUI view. Each view that draws
/// the words (`LibraryModeTitleView`) reads the name and the collapse from
/// here, and redraws when either changes.
@MainActor
final class LibraryModeTitleWords {
    /// The view's name.
    var name = "" {
        didSet {
            guard name != oldValue else { return }
            redraw()
            onResize()
        }
    }
    /// 0 at full size, 1 collapsed.
    var collapse: CGFloat = 0 {
        didSet {
            if collapse != oldValue { redraw() }
        }
    }
    /// Runs when the name changes, which changes the words' size.
    var onResize: () -> Void = {}

    /// The views that draw the words, which SwiftUI owns.
    private let views = NSHashTable<LibraryModeTitleView>.weakObjects()

    /// The words' box at `collapse`, as SwiftUI lays out a line of text: as
    /// wide as the words and as tall as the name's font's line, in whole
    /// pixels at `scale`, or as they are with no window.
    func size(collapse: CGFloat, scale: CGFloat?) -> CGSize {
        let line = TitleLine(collapse: collapse, scale: scale)
        let width = text(line, colors: nil).size().width
        return CGSize(
            width: TitleLine.pixels(width, scale, .up),
            height: line.ascent + line.descent
        )
    }

    /// How far below the box's top the name's baseline stands at `collapse`.
    func baseline(collapse: CGFloat, scale: CGFloat?) -> CGFloat {
        TitleLine(collapse: collapse, scale: scale).ascent
    }

    /// Draws the words at the current collapse in `colors`, from the top of
    /// `bounds`.
    fileprivate func draw(
        in bounds: CGRect,
        colors: LibraryModeTitleView.Colors,
        scale: CGFloat?
    ) {
        let line = TitleLine(collapse: collapse, scale: scale)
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

    fileprivate func add(_ view: LibraryModeTitleView) {
        views.add(view)
    }

    private func redraw() {
        for view in views.allObjects {
            view.needsDisplay = true
        }
    }

    /// The name and the chevron as one line, in `colors`, or uncoloured to
    /// be measured. The space between them is in the system font at its
    /// regular size, SwiftUI's default font.
    private func text(
        _ line: TitleLine,
        colors: LibraryModeTitleView.Colors?
    ) -> NSAttributedString {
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
            value: line.size * TitleLine.chevronLift,
            range: NSRange(location: 0, length: mark.length)
        )
        text.append(mark)
        return text
    }
}

/// A view that draws the heading's words, in the colours of the button that
/// holds it. SwiftUI makes one for each copy of the button's label.
final class LibraryModeTitleView: NSView {
    override var isFlipped: Bool { true }

    let words: LibraryModeTitleWords
    /// The colours of the name and the chevron, which the button that holds
    /// the words gives from its environment before they first draw.
    var colors: Colors? {
        didSet { needsDisplay = true }
    }

    init(words: LibraryModeTitleWords) {
        self.words = words
        super.init(frame: .zero)
        words.add(self)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override func draw(_ dirtyRect: NSRect) {
        guard let colors else {
            preconditionFailure("the heading's words draw with no colours")
        }
        words.draw(
            in: bounds,
            colors: colors,
            scale: window?.backingScaleFactor
        )
    }

    /// The colours of the words.
    struct Colors: Equatable {
        let name: NSColor
        let chevron: NSColor
    }
}

/// The name's font and measures at a collapse, each from the display role at
/// full size to the title role once collapsed.
private struct TitleLine {
    /// The chevron's size at full size and collapsed; its lift towards the cap
    /// height is a fraction of the name's size.
    static let chevronFull: CGFloat = 15
    static let chevronCollapsed: CGFloat = 8
    static let chevronLift: CGFloat = 0.23

    let size: CGFloat
    let tracking: CGFloat
    let chevron: CGFloat
    let font: NSFont
    /// The font's ascent and descent in whole pixels, as SwiftUI lays out a
    /// line, or as they are with no window.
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
        chevron = between(Self.chevronFull, Self.chevronCollapsed)
        font = .systemFont(
            ofSize: size,
            weight: ThemeText.display.platformWeight
        )
        ascent = Self.pixels(font.ascender, scale, .toNearestOrAwayFromZero)
        descent = Self.pixels(-font.descender, scale, .toNearestOrAwayFromZero)
    }

    /// `value` rounded by `rule` to whole pixels at `scale`; as it is with no
    /// window, which has no pixels.
    static func pixels(
        _ value: CGFloat,
        _ scale: CGFloat?,
        _ rule: FloatingPointRoundingRule
    ) -> CGFloat {
        guard let scale else { return value }
        return (value * scale).rounded(rule) / scale
    }
}

/// The heading's words as the label of the view-name button, filling the
/// size the heading gives the button.
struct LibraryModeTitle: NSViewRepresentable {
    let words: LibraryModeTitleWords
    let name: String

    func makeNSView(context: Context) -> LibraryModeTitleView {
        LibraryModeTitleView(words: words)
    }

    func updateNSView(_ view: LibraryModeTitleView, context: Context) {
        words.name = name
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
