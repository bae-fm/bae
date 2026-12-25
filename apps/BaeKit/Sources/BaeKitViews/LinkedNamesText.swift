import BaeKit
import SwiftUI

/// Names as one sentence, with each name that has a page a link inside the
/// text. `lead` is a word before the names, such as "by". The lead and the
/// words between names draw in `wordColor`, and each linked name in
/// `linkColor`. On a Mac a link underlines under the pointer, and
/// `pointerOver` names the link drawn as if the pointer were over it.
public struct LinkedNamesText: View {
    @CountsBody(LinkedNamesText.self)
    private var countsBody

    private let sentence: NameSentence
    private let text: ThemeText
    private let linkColor: Color
    private let wordColor: Color
    private let pointerOver: String?
    private let oneLine: Bool
    private let onOpen: (BridgePersonLink) -> Void

    public init(
        people: [BridgeNameLink],
        lead: String? = nil,
        text: ThemeText,
        linkColor: Color,
        wordColor: Color,
        pointerOver: String? = nil,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.init(
            sentence: NameSentence(people: people, lead: lead),
            text: text,
            linkColor: linkColor,
            wordColor: wordColor,
            pointerOver: pointerOver,
            oneLine: false,
            onOpen: onOpen
        )
    }

    /// A credit line's names and joins on one line, cut with “…” where the
    /// width is short. Each name that has a page opens it.
    public init(
        line: BridgeCreditLine,
        text: ThemeText,
        linkColor: Color,
        wordColor: Color,
        pointerOver: String? = nil,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.init(
            sentence: NameSentence(line: line),
            text: text,
            linkColor: linkColor,
            wordColor: wordColor,
            pointerOver: pointerOver,
            oneLine: true,
            onOpen: onOpen
        )
    }

    private init(
        sentence: NameSentence,
        text: ThemeText,
        linkColor: Color,
        wordColor: Color,
        pointerOver: String?,
        oneLine: Bool,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.oneLine = oneLine
        self.sentence = sentence
        self.text = text
        self.linkColor = linkColor
        self.wordColor = wordColor
        self.pointerOver = pointerOver
        self.onOpen = onOpen
    }

    public var body: some View {
        Group {
            #if os(macOS)
                // The guide's closure is not on the main actor, which the
                // measure needs, so the body measures for it.
                let baseline = MacNameSentenceView.firstBaseline(of: text)
                MacNameSentenceView(
                    sentence: sentence,
                    text: text,
                    linkColor: linkColor,
                    wordColor: wordColor,
                    pointerOver: pointerOver,
                    oneLine: oneLine,
                    onOpen: onOpen
                )
                .alignmentGuide(.firstTextBaseline) { _ in baseline }
            #else
                let (attributed, pages) = linked()
                Text(attributed)
                    .themeText(text)
                    .lineLimit(oneLine ? 1 : nil)
                    .environment(
                        \.openURL,
                        OpenURLAction { url in
                            // Every link in this text is one `linked()` made, so
                            // an address it did not make is not this view's.
                            guard let page = pages[url] else {
                                return .systemAction
                            }
                            onOpen(page)
                            return .handled
                        }
                    )
            #endif
        }
        .countsLayout(countsBody)
    }

    #if !os(macOS)
        /// The sentence, and the page each of its links opens.
        private func linked() -> (AttributedString, [URL: BridgePersonLink]) {
            var attributed = AttributedString()
            var pages: [URL: BridgePersonLink] = [:]
            for (index, run) in sentence.runs.enumerated() {
                var part = AttributedString(run.text)
                if let page = run.page {
                    var address = URLComponents()
                    address.scheme = "bae-name"
                    address.path = String(index)
                    guard let url = address.url else {
                        preconditionFailure("No address for run \(index)")
                    }
                    part.link = url
                    part.foregroundColor = linkColor
                    pages[url] = page
                }
                else {
                    part.foregroundColor = wordColor
                }
                attributed.append(part)
            }
            return (attributed, pages)
        }
    #endif
}
