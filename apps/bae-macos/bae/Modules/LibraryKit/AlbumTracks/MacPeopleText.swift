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
    private let drawsHover: Bool
    let onOpen: (BridgePersonLink) -> Void

    public init(
        person: BridgeNameLink,
        linkTint: Color? = nil,
        drawsHover: Bool = false,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.person = person
        self.linkTint = linkTint
        self.drawsHover = drawsHover
        self.onOpen = onOpen
    }

    public var body: some View {
        MacLinkText(text: person.name, tint: linkTint, drawsHover: drawsHover) {
            onOpen(person.link)
        }
        .countsLayout(countsBody)
    }
}

/// The names of a row as one sentence, joined as the viewer's language joins
/// a list, with each name linked to the person's page.
public struct MacPeopleText: View {
    @CountsBody(MacPeopleText.self)
    private var countsBody

    let people: [BridgeNameLink]
    /// A word before the names, such as "by".
    var lead: String?
    /// The colour of the lead and the words between names.
    var wordColor: Color = Theme.textPrimary
    /// The colour of a name that opens a page.
    var linkColor: Color = Theme.textPrimary
    private let pointerOver: String?
    let onOpen: (BridgePersonLink) -> Void

    public init(
        people: [BridgeNameLink],
        lead: String? = nil,
        wordColor: Color = Theme.textPrimary,
        linkColor: Color = Theme.textPrimary,
        pointerOver: String? = nil,
        onOpen: @escaping (BridgePersonLink) -> Void
    ) {
        self.people = people
        self.lead = lead
        self.wordColor = wordColor
        self.linkColor = linkColor
        self.pointerOver = pointerOver
        self.onOpen = onOpen
    }

    public var body: some View {
        LinkedNamesText(
            people: people,
            lead: lead,
            text: .body,
            linkColor: linkColor,
            wordColor: wordColor,
            pointerOver: pointerOver,
            onOpen: onOpen
        )
        .countsLayout(countsBody)
    }
}
