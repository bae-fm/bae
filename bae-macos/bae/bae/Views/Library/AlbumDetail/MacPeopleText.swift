import BaeKit
import SwiftUI

/// A name the library has a page for opens it, and any other name is plain
/// text.
struct MacNameText: View {
    let person: BridgeNameLink
    var linkTint: Color?
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        if let link = person.link {
            MacLinkText(text: person.name, tint: linkTint) { onOpen(link) }
        }
        else {
            Text(verbatim: person.name)
        }
    }
}

/// The names of a row, joined as the viewer's language joins a list.
struct MacPeopleText: View {
    let people: [BridgeNameLink]
    var linkTint: Color?
    /// The colour of the words between names; nil leaves them in the text
    /// around.
    var separatorTint: Color?
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        let separators = ListSeparators.between(people.count)
        FlowLayout(spacing: 0, rowSpacing: 0) {
            ForEach(Array(people.enumerated()), id: \.offset) { index, person in
                if index > 0 {
                    Text(verbatim: separators[index - 1])
                        .foregroundStyle(
                            separatorTint.map { AnyShapeStyle($0) }
                                ?? AnyShapeStyle(.foreground)
                        )
                }
                MacNameText(person: person, linkTint: linkTint, onOpen: onOpen)
            }
        }
    }
}

enum ListSeparators {
    /// The text the viewer's list formatter puts between each two of `count`
    /// items, in order. The formatter joins one private-use character per
    /// item, and the text between two of them is the separator.
    static func between(_ count: Int) -> [String] {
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
