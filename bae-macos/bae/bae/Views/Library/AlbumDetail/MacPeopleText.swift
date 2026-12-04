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

/// The names of a row as one sentence, joined as the viewer's language joins
/// a list, with each name that has a page a link inside the text.
struct MacPeopleText: View {
    let people: [BridgeNameLink]
    /// A word before the names, such as "by".
    var lead: String?
    var linkTint: Color?
    /// The colour of the lead and of the words between names; nil leaves them
    /// in the text around.
    var separatorTint: Color?
    let onOpen: (BridgePersonLink) -> Void

    var body: some View {
        LinkedNamesText(
            people: people,
            lead: lead,
            linkColor: linkTint ?? Theme.textPrimary,
            wordColor: separatorTint,
            onOpen: onOpen
        )
    }
}
