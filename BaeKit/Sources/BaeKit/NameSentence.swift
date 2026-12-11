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
public struct NameSentence {
    public struct Run {
        public let text: String
        public let page: BridgePersonLink?

        public init(text: String, page: BridgePersonLink?) {
            self.text = text
            self.page = page
        }
    }

    public let runs: [Run]

    public init(runs: [Run]) {
        self.runs = runs
    }

    /// The names of a credit line, each with the page its link opens, and
    /// the line's joins worded as the line words them.
    public init(line: BridgeCreditLine) {
        runs = line.linkedRuns
    }

    /// `lead` is a word before the names, such as "by".
    public init(people: [BridgeNameLink], lead: String?) {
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
