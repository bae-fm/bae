import BaeKit
import SwiftUI

/// A name opens its person's page.
struct MacNameText: View {
    @CountsBody(MacNameText.self)
    private var countsBody

    let person: BridgeNameLink
    var linkTint: Color?
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        MacLinkText(text: person.name, tint: linkTint) { onOpen(person.link) }
            .countsLayout(countsBody)
    }
}

/// The names of a row as one sentence, joined as the viewer's language joins
/// a list, with each name that has a page a link inside the text.
struct MacPeopleText: View {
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

    @Environment(\.pointerOverLink)
    private var pointerOverLink

    var body: some View {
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
