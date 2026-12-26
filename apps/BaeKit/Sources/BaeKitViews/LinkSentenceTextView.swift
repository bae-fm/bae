import BaeKit

#if os(macOS)
    import AppKit

    /// A sentence of words and links as an AppKit text view, since SwiftUI's
    /// `Text` gives no hover to one link inside it, and accessibility reads
    /// each link inside it as disabled: the view underlines the link under the
    /// pointer, shows the pointing hand over it, opens it on a click, and gives
    /// VoiceOver each link as an enabled link of its own.
    final class LinkSentenceTextView: NSTextView {
        /// A run of the sentence's words, which is a link or plain words.
        struct Run {
            let text: String
            let isLink: Bool
        }

        /// A link in the text: where it is and its words.
        private struct Link {
            let range: NSRange
            let name: String
        }

        /// Opens the link at an index of the sentence's links, in order.
        var onOpen: (Int) -> Void = { _ in }
        private let words: NSTextStorage
        private let textLayout: NSLayoutManager
        private let textBox: NSTextContainer
        private var links: [Link] = []
        private var linkElements: [SentenceLinkElement] = []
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
            preconditionFailure("LinkSentenceTextView is made in code")
        }

        /// Shows `runs` in `role`'s type, each link in `linkColor` and the
        /// other words in `wordColor`. `pointerOver` names the link drawn as
        /// if the pointer were over it.
        func show(
            _ runs: [Run],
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
            for run in runs {
                let start = attributed.length
                let attributes: [NSAttributedString.Key: Any] = [
                    .font: role.nsFont,
                    .kern: role.macOSTracking,
                    .paragraphStyle: style,
                    .foregroundColor: run.isLink ? linkColor : wordColor,
                ]
                attributed.append(
                    NSAttributedString(string: run.text, attributes: attributes)
                )
                if run.isLink {
                    links.append(
                        Link(
                            range: NSRange(
                                location: start,
                                length: attributed.length - start
                            ),
                            name: run.text
                        )
                    )
                }
            }
            // The elements stay while the links have the same words, since
            // VoiceOver keeps hold of the elements it was given.
            let same = links.map(\.name) == self.links.map(\.name)
            self.links = links
            if !same {
                linkElements = links.enumerated()
                    .map { index, link in
                        let element = SentenceLinkElement { [weak self] in
                            self?.onOpen(index)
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
            onOpen(index)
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
            isSoleLink ? .link : .staticText
        }

        /// Whether the sentence is one link and nothing else, which is a link
        /// and not a text with a link in it.
        private var isSoleLink: Bool {
            links.count == 1 && links[0].range.length == words.length
        }

        override func accessibilityPerformPress() -> Bool {
            guard isSoleLink else { return false }
            onOpen(0)
            return true
        }

        override func accessibilityLabel() -> String? {
            words.string
        }

        override func accessibilityChildren() -> [Any]? {
            // A view with no window is not on screen, so it has no frames to
            // give its links.
            guard let window, !isSoleLink else { return [] }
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
    private final class SentenceLinkElement: NSAccessibilityElement {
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

    extension LinkSentenceTextView {
        /// The size of the text laid out in `width`, or on one line when
        /// `width` is nil.
        func size(fitting width: CGFloat?) -> CGSize {
            // A proposal that is not a finite width, which SwiftUI makes while
            // it measures, asks for the text on one line.
            let wrapAt = width.flatMap { $0.isFinite ? $0 : nil }
            if oneLine {
                // The line's own width, cut to the proposal: a measure at
                // zero width lays out one line, never a letter to a line.
                let natural = used(in: CGFloat.greatestFiniteMagnitude)
                let fitted = min(
                    ceil(natural.width),
                    max(wrapAt ?? .infinity, 0)
                )
                _ = used(in: fitted)
                return CGSize(width: fitted, height: ceil(natural.height))
            }
            let wrapped = used(in: wrapAt ?? CGFloat.greatestFiniteMagnitude)
            return CGSize(
                width: ceil(wrapped.width),
                height: ceil(wrapped.height)
            )
        }

        /// The area the text takes laid out in a box `width` wide.
        private func used(in width: CGFloat) -> CGRect {
            textBox.size = NSSize(
                width: width,
                height: CGFloat.greatestFiniteMagnitude
            )
            textLayout.ensureLayout(for: textBox)
            // The union of the lines' used parts, not `usedRect(for:)`: that
            // rectangle is the whole box once only the box's width changed.
            var used = CGRect.null
            textLayout.enumerateLineFragments(
                forGlyphRange: textLayout.glyphRange(for: textBox)
            ) { _, line, _, _, _ in
                used = used.union(line)
            }
            return used.isNull ? .zero : used
        }
    }
#endif
