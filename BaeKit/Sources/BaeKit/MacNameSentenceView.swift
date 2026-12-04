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
        let onOpen: (BridgePersonLink) -> Void

        func makeNSView(context: Context) -> NameTextView {
            NameTextView()
        }

        func updateNSView(_ view: NameTextView, context: Context) {
            view.onOpen = onOpen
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
        private var links: [Link] = []
        private var hovered: Int?
        private var pointerOver: String?

        init() {
            let storage = NSTextStorage()
            let layout = NSLayoutManager()
            let container = NSTextContainer(
                size: NSSize(width: 0, height: CGFloat.greatestFiniteMagnitude)
            )
            container.lineFragmentPadding = 0
            storage.addLayoutManager(layout)
            layout.addTextContainer(container)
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
            if let line = role.macOSLine {
                style.minimumLineHeight = line
                style.maximumLineHeight = line
            }
            let attributed = NSMutableAttributedString()
            var links: [Link] = []
            for (index, run) in sentence.runs.enumerated() {
                let start = attributed.length
                var attributes: [NSAttributedString.Key: Any] = [
                    .font: role.nsFont,
                    .kern: role.macOSTracking,
                    .paragraphStyle: style,
                    .foregroundColor: run.page == nil ? wordColor : linkColor,
                ]
                if run.page != nil {
                    // A link in the text, for VoiceOver to find; a click opens
                    // the page through `links`.
                    attributes[.link] = URL(string: "bae-name:\(index)")
                }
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
            self.links = links
            self.pointerOver = pointerOver
            textStorage?.setAttributedString(attributed)
            refreshUnderlines()
            invalidateIntrinsicContentSize()
            window?.invalidateCursorRects(for: self)
        }

        /// The size of the text laid out in `width`, or on one line when
        /// `width` is nil.
        func size(fitting width: CGFloat?) -> CGSize {
            guard let container = textContainer, let layout = layoutManager
            else {
                preconditionFailure("a text view made in code has a layout")
            }
            container.size = NSSize(
                width: width ?? CGFloat.greatestFiniteMagnitude,
                height: CGFloat.greatestFiniteMagnitude
            )
            layout.ensureLayout(for: container)
            let used = layout.usedRect(for: container)
            let size = CGSize(
                width: ceil(width ?? used.width),
                height: ceil(used.height)
            )
            frame.size = size
            return size
        }

        /// How far down the first line the baseline is.
        var firstBaseline: CGFloat {
            guard let layout = layoutManager, layout.numberOfGlyphs > 0 else {
                return 0
            }
            let line = layout.lineFragmentRect(
                forGlyphAt: 0,
                effectiveRange: nil
            )
            return line.minY + layout.location(forGlyphAt: 0).y
        }

        private func refreshUnderlines() {
            guard let storage = textStorage else { return }
            storage.beginEditing()
            for (index, link) in links.enumerated() {
                let under = index == hovered || link.name == pointerOver
                if under {
                    storage.addAttribute(
                        .underlineStyle,
                        value: NSUnderlineStyle.single.rawValue,
                        range: link.range
                    )
                }
                else {
                    storage.removeAttribute(.underlineStyle, range: link.range)
                }
            }
            storage.endEditing()
        }

        /// The link under `point`, in this view's coordinates.
        private func link(at point: NSPoint) -> Int? {
            guard let layout = layoutManager, let container = textContainer,
                layout.numberOfGlyphs > 0
            else { return nil }
            let glyph = layout.glyphIndex(for: point, in: container)
            let glyphs = NSRange(location: glyph, length: 1)
            guard
                layout.boundingRect(forGlyphRange: glyphs, in: container)
                    .contains(point)
            else { return nil }
            let character = layout.characterIndexForGlyph(at: glyph)
            return links.firstIndex { NSLocationInRange(character, $0.range) }
        }

        private func moveHover(to index: Int?) {
            guard index != hovered else { return }
            hovered = index
            refreshUnderlines()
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
            guard let layout = layoutManager, let container = textContainer
            else { return }
            for link in links {
                let glyphs = layout.glyphRange(
                    forCharacterRange: link.range,
                    actualCharacterRange: nil
                )
                layout.enumerateEnclosingRects(
                    forGlyphRange: glyphs,
                    withinSelectedGlyphRange: NSRange(
                        location: NSNotFound,
                        length: 0
                    ),
                    in: container
                ) { rect, _ in
                    self.addCursorRect(rect, cursor: .pointingHand)
                }
            }
        }

        override var isFlipped: Bool { true }
    }
#endif
