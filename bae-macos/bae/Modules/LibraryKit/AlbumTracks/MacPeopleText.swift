import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// A name opens its person's page.
public struct MacNameText: View {
    @CountsBody(MacNameText.self)
    private var countsBody

    let person: BridgeNameLink
    var linkTint: Color?
    let onOpen: (BridgePersonLink) -> Void

    public init(
        person: BridgeNameLink,
        linkTint: Color? = nil,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.person = person
        self.linkTint = linkTint
        self.onOpen = onOpen
    }

    public var body: some View {
        Group {
            if let link = person.link {
                MacLinkText(text: person.name, tint: linkTint) { onOpen(link) }
            }
            else {
                Text(verbatim: person.name)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The names of a row as one sentence, joined as the viewer's language joins
/// a list, with each name that has a page a link inside the text.
public struct MacPeopleText: View {
    @CountsBody(MacPeopleText.self)
    private var countsBody

    let people: [BridgeNameLink]
    /// A word before the names, such as "by".
    var lead: String?
    /// The colour of the lead, of the words between names and of a name with
    /// no page.
    var wordColor: Color = Theme.textPrimary
    /// The colour of a name that opens a page.
    var linkColor: Color = Theme.textPrimary
    let onOpen: (BridgePersonLink) -> Void

    public init(
        people: [BridgeNameLink],
        lead: String? = nil,
        wordColor: Color = Theme.textPrimary,
        linkColor: Color = Theme.textPrimary,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.people = people
        self.lead = lead
        self.wordColor = wordColor
        self.linkColor = linkColor
        self.onOpen = onOpen
    }

    @Environment(\.pointerOverLink)
    private var pointerOverLink

    public var body: some View {
        LinkedNamesText(
            people: people,
            lead: lead,
            text: .body,
            linkColor: linkColor,
            wordColor: wordColor,
            pointerOver: pointerOverLink,
            onOpen: onOpen
        )
        .countsLayout(countsBody)
    }
}
