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
        Text(sentence)
            .environment(
                \.openURL,
                OpenURLAction { url in
                    onOpen(Self.person(at: url, in: people))
                    return .handled
                }
            )
    }

    private static let scheme = "bae-name"

    /// A link's address is the position of its name in the list. Only
    /// `sentence` makes these addresses, so any other is a bug.
    private static func person(at url: URL, in people: [BridgeNameLink])
        -> BridgePersonLink
    {
        guard url.scheme == scheme, let index = Int(url.path()),
            people.indices.contains(index), let link = people[index].link
        else {
            preconditionFailure("No linked name at \(url)")
        }
        return link
    }

    var sentence: AttributedString {
        var text = AttributedString()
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
            if person.link != nil {
                name.link = URL(string: "\(Self.scheme):\(index)")
                name.foregroundColor = linkColor
            }
            text.append(name)
        }
        return text
    }
}
