import BaeKit

#if os(macOS)
    import AppKit
    import SwiftUI

    /// A sentence whose Markdown links open their addresses, as a
    /// `LinkSentenceTextView`, so VoiceOver reads each link as an enabled link
    /// of its own: in `text`'s type, the links in `linkColor` and the other
    /// words in `wordColor`.
    public struct MacLinkedText: View {
        @CountsBody(MacLinkedText.self)
        private var countsBody

        private let sentence: AttributedString
        private let text: ThemeText
        private let linkColor: Color
        private let wordColor: Color

        public init(
            _ sentence: AttributedString,
            text: ThemeText,
            linkColor: Color,
            wordColor: Color
        ) {
            self.sentence = sentence
            self.text = text
            self.linkColor = linkColor
            self.wordColor = wordColor
        }

        public var body: some View {
            AddressSentenceView(
                sentence: sentence,
                text: text,
                linkColor: linkColor,
                wordColor: wordColor
            )
            .countsLayout(countsBody)
        }
    }

    /// The text view behind `MacLinkedText`.
    private struct AddressSentenceView: NSViewRepresentable {
        let sentence: AttributedString
        let text: ThemeText
        let linkColor: Color
        let wordColor: Color

        func makeNSView(context: Context) -> LinkSentenceTextView {
            LinkSentenceTextView()
        }

        func updateNSView(_ view: LinkSentenceTextView, context: Context) {
            let runs = sentence.runs[\.link]
                .map { address, range in
                    (text: String(sentence[range].characters), address: address)
                }
            let addresses = runs.compactMap(\.address)
            let openURL = context.environment.openURL
            view.onOpen = { index in openURL(addresses[index]) }
            view.show(
                runs.map {
                    LinkSentenceTextView.Run(
                        text: $0.text,
                        isLink: $0.address != nil
                    )
                },
                text: text,
                linkColor: NSColor(linkColor),
                wordColor: NSColor(wordColor),
                pointerOver: nil
            )
        }

        func sizeThatFits(
            _ proposal: ProposedViewSize,
            nsView view: LinkSentenceTextView,
            context: Context
        ) -> CGSize? {
            view.size(fitting: proposal.width)
        }
    }
#endif
