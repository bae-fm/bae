import BaeKit

#if os(macOS)
    import AppKit
    import SwiftUI

    /// A sentence whose Markdown links open their addresses, as a
    /// `LinkSentenceTextView`, so VoiceOver reads each link as an enabled link
    /// of its own: in the detail text style, the links in the accent colour and
    /// the other words in the secondary text colour.
    public struct MacLinkedText: View {
        @CountsBody(MacLinkedText.self)
        private var countsBody

        private let sentence: AttributedString

        public init(_ sentence: AttributedString) {
            self.sentence = sentence
        }

        public var body: some View {
            AddressSentenceView(sentence: sentence)
                .countsLayout(countsBody)
        }
    }

    /// The text view behind `MacLinkedText`.
    private struct AddressSentenceView: NSViewRepresentable {
        let sentence: AttributedString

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
                text: .detail,
                linkColor: NSColor(Theme.accent),
                wordColor: NSColor(Theme.textSecondary),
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
