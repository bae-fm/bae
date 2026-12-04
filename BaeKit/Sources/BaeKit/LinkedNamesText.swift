import OSLog
import SwiftUI

/// The text the viewer's list formatter puts between each two of `count`
/// items, in order. The formatter joins one private-use character per item,
/// and the text between two of them is the separator.
public enum ListSeparators {
    public static func between(_ count: Int) -> [String] {
        guard count > 1 else { return [] }
        let marks = (0..<count)
            .map { index in
                guard let scalar = Unicode.Scalar(0xE000 + index) else {
                    preconditionFailure("No private-use character for \(index)")
                }
                return String(Character(scalar))
            }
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

/// Names as one sentence, joined as the viewer's language joins a list, with
/// each name that has a page a link inside the text. `lead` is a word before
/// the names, such as "by".
public struct LinkedNamesText: View {
    private let people: [BridgeNameLink]
    private let lead: String?
    private let linkColor: Color
    private let wordColor: Color?
    private let onOpen: (BridgePersonLink) -> Void

    @Environment(BugReports.self)
    private var bugReports

    private static let logger = Logger.bae("LinkedNames")

    /// `linkColor` is the colour of the names that open a page. `wordColor`
    /// is the colour of the lead and the words between names; nil leaves them
    /// in the colour of the text around.
    public init(
        people: [BridgeNameLink],
        lead: String? = nil,
        linkColor: Color,
        wordColor: Color? = nil,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.people = people
        self.lead = lead
        self.linkColor = linkColor
        self.wordColor = wordColor
        self.onOpen = onOpen
    }

    public var body: some View {
        let (sentence, pages) = linked()
        Text(sentence)
            .environment(
                \.openURL,
                OpenURLAction { url in
                    // The sentence made every address in its text, so an
                    // address with no page is a bug.
                    guard let link = pages[url] else {
                        Self.logger.reportBug(
                            operation: "Open a linked name",
                            detail: "No page for the address \(url)",
                            to: bugReports
                        )
                        return .handled
                    }
                    onOpen(link)
                    return .handled
                }
            )
    }

    /// The sentence, and the page each of its links opens. A link's address
    /// is made here for its name's position, and no other address is in the
    /// text.
    private func linked() -> (AttributedString, [URL: BridgePersonLink]) {
        var text = AttributedString()
        var pages: [URL: BridgePersonLink] = [:]
        func words(_ string: String) {
            var run = AttributedString(string)
            run.foregroundColor = wordColor
            text.append(run)
        }
        if let lead {
            words(lead + " ")
        }
        let separators = ListSeparators.between(people.count)
        for (index, person) in people.enumerated() {
            if index > 0 {
                words(separators[index - 1])
            }
            var name = AttributedString(person.name)
            if let link = person.link {
                var parts = URLComponents()
                parts.scheme = "bae-name"
                parts.path = String(index)
                guard let url = parts.url else {
                    preconditionFailure("No address for name \(index)")
                }
                name.link = url
                name.foregroundColor = linkColor
                pages[url] = link
            }
            text.append(name)
        }
        return (text, pages)
    }
}
