import BaeKit
import BaeKitViews
import SwiftUI

/// A person's small picture, or initials, beside their name, as a history row
/// ends in whose play it was. `strong` is a playlist header's owner line: the
/// name in semibold at the size of the text around it.
public struct MacPersonTag: View {
    @CountsBody(MacPersonTag.self)
    private var countsBody

    let person: BridgeMemberRef
    var strong = false

    public init(
        person: BridgeMemberRef,
        strong: Bool = false
    ) {
        self.person = person
        self.strong = strong
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.compact) {
            Avatar(
                initials: person.initials,
                picture: person.avatarVersion.map { (person.member, $0) },
                size: strong ? 16 : 18
            )
            Text(verbatim: person.name)
                .themeText(strong ? .strong : .detail)
                .lineLimit(1)
        }
        .foregroundStyle(Theme.textSecondary)
        .countsLayout(countsBody)
    }
}
