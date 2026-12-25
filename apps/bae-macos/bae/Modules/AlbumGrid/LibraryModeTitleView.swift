import AppKit
import BaeKit
import MacServices
import SwiftUI

/// The words of the library's heading: the view's name with a chevron after
/// it, at the size the heading's collapse gives, from the display role at
/// full size to the title role once collapsed. The heading keeps one and sets
/// its collapse in its own layout pass (`MacLibraryHeading`), so a scroll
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
    /// The words' base writing direction, the chevron after the name in it.
    var direction = LayoutDirection.leftToRight {
        didSet {
            if direction != oldValue { redraw() }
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

    /// The layers of the views that draw the words.
    var layers: [CALayer] {
        views.allObjects.compactMap(\.layer)
    }

    /// The words' box at `collapse`, as SwiftUI lays out a line of text: as
    /// wide as the words and as tall as the name's font's line, in whole
    /// pixels at `scale`, or as they are with no window.
    func size(collapse: CGFloat, scale: CGFloat?) -> CGSize {
        let line = TitleLine(collapse: collapse, scale: scale)
        let width = text(line, colors: nil).size().width
        return CGSize(
            width: width.inWholePixels(at: scale, .up),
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
    /// be measured, with the chevron's box on the name's baseline.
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
        // An empty picture as wide as the space between the two.
        let space = NSTextAttachment()
        space.image = NSImage(size: NSSize(width: line.chevronGap, height: 1))
        text.append(NSAttributedString(attachment: space))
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
        text.append(NSAttributedString(attachment: chevron))
        let paragraph = NSMutableParagraphStyle()
        paragraph.baseWritingDirection =
            direction == .rightToLeft ? .rightToLeft : .leftToRight
        text.addAttribute(
            .paragraphStyle,
            value: paragraph,
            range: NSRange(location: 0, length: text.length)
        )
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
        // The layer holds the words as drawn at the size the view has, so a
        // motion that resizes the view stretches them on the compositor.
        wantsLayer = true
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
    let tracking: CGFloat
    /// The chevron's point size, and its space after the name.
    let chevron: CGFloat
    let chevronGap: CGFloat
    let font: NSFont
    /// The font's ascent and descent in whole pixels, as SwiftUI lays out a
    /// line, or as they are with no window.
    let ascent: CGFloat
    let descent: CGFloat

    init(collapse: CGFloat, scale: CGFloat?) {
        let size = HeaderCollapse.between(
            ThemeText.display.macOSSize,
            ThemeText.title.macOSSize,
            at: collapse
        )
        tracking = HeaderCollapse.between(
            ThemeText.display.macOSTracking,
            ThemeText.title.macOSTracking,
            at: collapse
        )
        chevron = HeaderCollapse.between(
            ThemeIcon.medium.size,
            ThemeIcon.badge.size,
            at: collapse
        )
        chevronGap = HeaderCollapse.between(
            ThemeSpace.related + ThemeSpace.line,
            ThemeSpace.compact,
            at: collapse
        )
        font = .system(
            size: size,
            weightAxis: HeaderCollapse.between(
                ThemeText.display.cssWeight,
                ThemeText.title.cssWeight,
                at: collapse
            )
        )
        ascent = font.ascender.inWholePixels(at: scale)
        descent = (-font.descender).inWholePixels(at: scale)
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
