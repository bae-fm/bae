import BaeKit

#if os(macOS)
    import AppKit
    import SwiftUI

    /// A sentence of names as a `LinkSentenceTextView`: the view underlines
    /// the link under the pointer, shows the pointing hand over it, and opens
    /// its page on a click.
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

        func makeNSView(context: Context) -> LinkSentenceTextView {
            LinkSentenceTextView()
        }

        func updateNSView(_ view: LinkSentenceTextView, context: Context) {
            let pages = sentence.runs.compactMap(\.page)
            view.onOpen = { [onOpen] index in onOpen(pages[index]) }
            view.oneLine = oneLine
            view.show(
                sentence.runs.map {
                    LinkSentenceTextView.Run(
                        text: $0.text,
                        isLink: $0.page != nil
                    )
                },
                text: text,
                linkColor: NSColor(linkColor),
                wordColor: NSColor(wordColor),
                pointerOver: pointerOver
            )
        }

        func sizeThatFits(
            _ proposal: ProposedViewSize,
            nsView view: LinkSentenceTextView,
            context: Context
        ) -> CGSize? {
            view.size(fitting: proposal.width)
        }

        /// How far down the first line the baseline is, which a row aligns to
        /// the baseline of the words beside it.
        @MainActor
        static func firstBaseline(of text: ThemeText) -> CGFloat {
            let view = LinkSentenceTextView()
            view.show(
                [LinkSentenceTextView.Run(text: "Ag", isLink: false)],
                text: text,
                linkColor: .labelColor,
                wordColor: .labelColor,
                pointerOver: nil
            )
            _ = view.size(fitting: nil)
            return view.firstBaseline
        }
    }
#endif
