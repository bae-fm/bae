import SwiftUI

/// The text the viewer's list formatter puts between each two of `count`
/// items, in order. The formatter joins one private-use character per item,
/// and the text between two of them is the separator.
public enum ListSeparators {
    /// One private-use character for each of `count` items, which no text
    /// holds: stand-ins for items inside text a formatter words.
    static func markers(_ count: Int) -> [String] {
        (0..<count)
            .map { index in
                guard let scalar = Unicode.Scalar(0xE000 + index) else {
                    preconditionFailure("No private-use character for \(index)")
                }
                return String(Character(scalar))
            }
    }

    public static func between(_ count: Int) -> [String] {
        guard count > 1 else { return [] }
        let marks = markers(count)
        var rest = Substring(ListFormatter.localizedString(byJoining: marks))
        var separators: [String] = []
        for mark in marks {
            guard let range = rest.range(of: mark) else {
                preconditionFailure("The list formatter dropped an item")
            }
            if mark != marks[0] {
                separators.append(String(rest[..<range.lowerBound]))
            }
            rest = rest[range.upperBound...]
        }
        return separators
    }
}

/// A sentence of names as runs of text, joined as the viewer's language joins
/// a list. Only a name with a page carries that page: a name with none is
/// plain text, and no run can be tapped without one.
struct NameSentence {
    struct Run {
        let text: String
        let page: BridgePersonLink?
    }

    let runs: [Run]

    init(runs: [Run]) {
        self.runs = runs
    }

    /// The names of a credit line, each with the page its link opens, and
    /// the line's joins worded as the line words them.
    init(line: BridgeCreditLine) {
        runs = line.linkedRuns
    }

    /// `lead` is a word before the names, such as "by".
    init(people: [BridgeNameLink], lead: String?) {
        var runs: [Run] = []
        if let lead {
            runs.append(Run(text: lead + " ", page: nil))
        }
        let separators = ListSeparators.between(people.count)
        for (index, person) in people.enumerated() {
            if index > 0 {
                runs.append(Run(text: separators[index - 1], page: nil))
            }
            runs.append(Run(text: person.name, page: person.link))
        }
        self.runs = runs
    }
}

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

    /// A credit line's names, each that has a page a link, with the line's
    /// joins as its words. `oneLine` keeps the line on one line, cut with "…"
    /// at its end where the width is short.
    public init(
        line: BridgeCreditLine,
        text: ThemeText,
        linkColor: Color,
        wordColor: Color,
        pointerOver: String? = nil,
        oneLine: Bool = false,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.init(
            sentence: NameSentence(line: line),
            text: text,
            linkColor: linkColor,
            wordColor: wordColor,
            pointerOver: pointerOver,
            oneLine: oneLine,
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
                MacNameSentenceView(
                    sentence: sentence,
                    text: text,
                    linkColor: linkColor,
                    wordColor: wordColor,
                    pointerOver: pointerOver,
                    oneLine: oneLine,
                    onOpen: onOpen
                )
                .alignmentGuide(.firstTextBaseline) { _ in
                    MacNameSentenceView.firstBaseline(of: text)
                }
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
