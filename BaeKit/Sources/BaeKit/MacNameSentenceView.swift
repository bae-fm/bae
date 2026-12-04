#if os(macOS)
    import AppKit
    import SwiftUI

    /// A sentence of names as an AppKit text view, since SwiftUI's `Text`
    /// gives no hover to one link inside it: the view underlines the link
    /// under the pointer, shows the pointing hand over it, and opens its page
    /// on a click.
    struct MacNameSentenceView: NSViewRepresentable {
        let sentence: NameSentence
        let text: ThemeText
        let linkColor: Color
        let wordColor: Color
        let pointerOver: String?
        /// Keep the sentence on one line, cut with "…" at its end where the
        /// width is short.
        let oneLine: Bool
        let onOpen: (BridgePersonLink) -> Void

        func makeNSView(context: Context) -> NameTextView {
            NameTextView()
        }

        func updateNSView(_ view: NameTextView, context: Context) {
            view.onOpen = onOpen
            view.oneLine = oneLine
            view.show(
                sentence,
                text: text,
                linkColor: NSColor(linkColor),
                wordColor: NSColor(wordColor),
                pointerOver: pointerOver
            )
        }

        func sizeThatFits(
            _ proposal: ProposedViewSize,
            nsView view: NameTextView,
            context: Context
        ) -> CGSize? {
            view.size(fitting: proposal.width)
        }

        /// How far down the first line the baseline is, which a row aligns to
        /// the baseline of the words beside it.
        @MainActor
        static func firstBaseline(of text: ThemeText) -> CGFloat {
            let view = NameTextView()
            view.show(
                NameSentence(runs: [.init(text: "Ag", page: nil)]),
                text: text,
                linkColor: .labelColor,
                wordColor: .labelColor,
                pointerOver: nil
            )
            _ = view.size(fitting: nil)
            return view.firstBaseline
        }
    }

    /// The text view behind `MacNameSentenceView`.
    final class NameTextView: NSTextView {
        /// A link in the text: where it is, the page it opens and its name.
        private struct Link {
            let range: NSRange
            let page: BridgePersonLink
            let name: String
        }

        var onOpen: (BridgePersonLink) -> Void = { _ in }
        private let words: NSTextStorage
        private let textLayout: NSLayoutManager
        private let textBox: NSTextContainer
        private var links: [Link] = []
        private var linkElements: [NameLinkElement] = []
        private var hovered: Int?
        private var pointerOver: String?
        /// Keep the sentence on one line, cut with "…" where the width is
        /// short.
        var oneLine = false

        init() {
            let storage = NSTextStorage()
            let layout = NSLayoutManager()
            let container = NSTextContainer(
                size: NSSize(width: 0, height: CGFloat.greatestFiniteMagnitude)
            )
            container.lineFragmentPadding = 0
            storage.addLayoutManager(layout)
            layout.addTextContainer(container)
            self.words = storage
            self.textLayout = layout
            self.textBox = container
            super.init(frame: .zero, textContainer: container)
            drawsBackground = false
            isEditable = false
            isSelectable = false
            isRichText = true
            textContainerInset = .zero
            isHorizontallyResizable = false
            isVerticallyResizable = false
            linkTextAttributes = [:]
            addTrackingArea(
                NSTrackingArea(
                    rect: .zero,
                    options: [
                        .mouseMoved, .mouseEnteredAndExited, .activeAlways,
                        .inVisibleRect,
                    ],
                    owner: self
                )
            )
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) {
            preconditionFailure("NameTextView is made in code")
        }

        func show(
            _ sentence: NameSentence,
            text role: ThemeText,
            linkColor: NSColor,
            wordColor: NSColor,
            pointerOver: String?
        ) {
            let style = NSMutableParagraphStyle()
            style.lineBreakMode = oneLine ? .byTruncatingTail : .byWordWrapping
            textBox.maximumNumberOfLines = oneLine ? 1 : 0
            if let line = role.macOSLine {
                style.minimumLineHeight = line
                style.maximumLineHeight = line
            }
            let attributed = NSMutableAttributedString()
            var links: [Link] = []
            for run in sentence.runs {
                let start = attributed.length
                let attributes: [NSAttributedString.Key: Any] = [
                    .font: role.nsFont,
                    .kern: role.macOSTracking,
                    .paragraphStyle: style,
                    .foregroundColor: run.page == nil ? wordColor : linkColor,
                ]
                attributed.append(
                    NSAttributedString(string: run.text, attributes: attributes)
                )
                if let page = run.page {
                    links.append(
                        Link(
                            range: NSRange(
                                location: start,
                                length: attributed.length - start
                            ),
                            page: page,
                            name: run.text
                        )
                    )
                }
            }
            // The elements stay while the links are the same ones, since
            // VoiceOver keeps hold of the elements it was given.
            let same =
                links.count == self.links.count
                && zip(links, self.links)
                    .allSatisfy {
                        $0.name == $1.name && $0.page == $1.page
                    }
            self.links = links
            if !same {
                linkElements = links.map { link in
                    let element = NameLinkElement { [weak self] in
                        self?.onOpen(link.page)
                    }
                    element.setAccessibilityRole(.link)
                    element.setAccessibilityEnabled(true)
                    element.setAccessibilityLabel(link.name)
                    element.setAccessibilityParent(self)
                    return element
                }
            }
            self.pointerOver = pointerOver
            words.setAttributedString(attributed)
            refreshUnderlines()
            invalidateIntrinsicContentSize()
            window?.invalidateCursorRects(for: self)
        }

        /// How far down the first line the baseline is.
        var firstBaseline: CGFloat {
            let line = textLayout.lineFragmentRect(
                forGlyphAt: 0,
                effectiveRange: nil
            )
            return line.minY + textLayout.location(forGlyphAt: 0).y
        }

        private func refreshUnderlines() {
            words.beginEditing()
            for (index, link) in links.enumerated() {
                let under = index == hovered || link.name == pointerOver
                if under {
                    words.addAttribute(
                        .underlineStyle,
                        value: NSUnderlineStyle.single.rawValue,
                        range: link.range
                    )
                }
                else {
                    words.removeAttribute(.underlineStyle, range: link.range)
                }
            }
            words.endEditing()
        }

        /// The link under `point`, in this view's coordinates.
        private func link(at point: NSPoint) -> Int? {
            if links.isEmpty { return nil }
            let glyph = textLayout.glyphIndex(for: point, in: textBox)
            let glyphs = NSRange(location: glyph, length: 1)
            guard
                textLayout.boundingRect(forGlyphRange: glyphs, in: textBox)
                    .contains(point)
            else { return nil }
            let character = textLayout.characterIndexForGlyph(at: glyph)
            return links.firstIndex { NSLocationInRange(character, $0.range) }
        }

        private func moveHover(to index: Int?) {
            guard index != hovered else { return }
            hovered = index
            refreshUnderlines()
        }

        /// The text wraps where the view is placed, which can differ from the
        /// width last proposed while SwiftUI measured.
        override func layout() {
            super.layout()
            if bounds.width > 0, textBox.size.width != bounds.width {
                textBox.size.width = bounds.width
                needsDisplay = true
                window?.invalidateCursorRects(for: self)
            }
        }

        override func mouseMoved(with event: NSEvent) {
            moveHover(to: link(at: convert(event.locationInWindow, from: nil)))
        }

        override func mouseExited(with event: NSEvent) {
            moveHover(to: nil)
        }

        override func mouseDown(with event: NSEvent) {
            guard
                let index = link(
                    at: convert(event.locationInWindow, from: nil)
                )
            else { return }
            onOpen(links[index].page)
        }

        override func resetCursorRects() {
            for link in links {
                let glyphs = textLayout.glyphRange(
                    forCharacterRange: link.range,
                    actualCharacterRange: nil
                )
                textLayout.enumerateEnclosingRects(
                    forGlyphRange: glyphs,
                    withinSelectedGlyphRange: NSRange(
                        location: NSNotFound,
                        length: 0
                    ),
                    in: textBox
                ) { rect, _ in
                    self.addCursorRect(rect, cursor: .pointingHand)
                }
            }
        }

        override var isFlipped: Bool { true }

        // VoiceOver reads the sentence as one text, and each link in it as a
        // link of its own that a press opens.
        override func accessibilityRole() -> NSAccessibility.Role? {
            soleLink == nil ? .staticText : .link
        }

        /// The page of a sentence that is one linked name and nothing else,
        /// which is a link and not a text with a link in it.
        private var soleLink: BridgePersonLink? {
            links.count == 1 && links[0].range.length == words.length
                ? links[0].page : nil
        }

        override func accessibilityPerformPress() -> Bool {
            guard let page = soleLink else { return false }
            onOpen(page)
            return true
        }

        override func accessibilityLabel() -> String? {
            words.string
        }

        override func accessibilityChildren() -> [Any]? {
            // A view with no window is not on screen, so it has no frames to
            // give its links.
            guard let window, soleLink == nil else { return [] }
            // The same elements each time, since accessibility keeps hold of
            // the ones it was given.
            for (link, element) in zip(links, linkElements) {
                let glyphs = textLayout.glyphRange(
                    forCharacterRange: link.range,
                    actualCharacterRange: nil
                )
                let local = textLayout.boundingRect(
                    forGlyphRange: glyphs,
                    in: textBox
                )
                // The frame in screen coordinates, which is where
                // accessibility places an element.
                element.setAccessibilityFrame(
                    window.convertToScreen(convert(local, to: nil))
                )
            }
            return linkElements
        }
    }

    /// A link of the sentence, for VoiceOver.
    private final class NameLinkElement: NSAccessibilityElement {
        private let open: () -> Void

        init(open: @escaping () -> Void) {
            self.open = open
            super.init()
        }

        override func accessibilityPerformPress() -> Bool {
            open()
            return true
        }
    }

    extension NameTextView {
        /// The size of the text laid out in `width`, or on one line when
        /// `width` is nil.
        func size(fitting width: CGFloat?) -> CGSize {
            // A proposal that is not a finite width, which SwiftUI makes while
            // it measures, asks for the text on one line.
            let wrapAt = width.flatMap { $0.isFinite ? $0 : nil }
            if oneLine {
                // The line's own width, cut to the proposal: a measure at
                // zero width lays out one line, never a letter to a line.
                textBox.size = NSSize(
                    width: CGFloat.greatestFiniteMagnitude,
                    height: CGFloat.greatestFiniteMagnitude
                )
                textLayout.ensureLayout(for: textBox)
                let used = textLayout.usedRect(for: textBox)
                let fitted = min(ceil(used.width), max(wrapAt ?? .infinity, 0))
                textBox.size = NSSize(
                    width: fitted,
                    height: CGFloat.greatestFiniteMagnitude
                )
                textLayout.ensureLayout(for: textBox)
                return CGSize(width: fitted, height: ceil(used.height))
            }
            textBox.size = NSSize(
                width: wrapAt ?? CGFloat.greatestFiniteMagnitude,
                height: CGFloat.greatestFiniteMagnitude
            )
            textLayout.ensureLayout(for: textBox)
            let used = textLayout.usedRect(for: textBox)
            return CGSize(
                width: ceil(used.width),
                height: ceil(used.height)
            )
        }
    }
#endif
