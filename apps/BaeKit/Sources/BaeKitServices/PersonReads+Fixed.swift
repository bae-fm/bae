import BaeKit
import BaeKitStore

#if DEBUG
    import Foundation

    extension PersonReads {
        /// The reads of one person's page over fixed values, for shots and
        /// tests: each Albums or role section lists the tiles `albums` gives
        /// for it, Members and Member of list `members`, and the Works
        /// section lists `works`, of which the page shows as many as that
        /// section of `sections` says. Debug builds only.
        public static func fixed(
            head: BridgePersonHead,
            sections: [BridgePersonSection],
            shownText: BridgePersonShownText = BridgePersonShownText(
                bio: nil,
                links: nil,
                discogsPage: nil
            ),
            albums:
                @escaping @Sendable (BridgePersonSectionKind)
                -> [BridgeAlbumAppearance] = { _ in [] },
            members: [BridgePersonMember] = [],
            membersDiscogs: BridgeMembershipDiscogsPages =
                BridgeMembershipDiscogsPages(personPage: nil, seeAll: nil),
            works: [BridgePersonWork] = []
        ) -> PersonReads {
            let answers = UnansweredCount()
            let worksShown = sections.first { $0.kind == .works }
                .map { Int($0.shown) }
            return PersonReads(
                // Fixed values have no core to download a person's data.
                openPage: { _ in () },
                head: {
                    .fixed(answers: answers) { id in
                        id == head.personId ? head : nil
                    }
                },
                sections: { _, _ in
                    .fixed(BridgePersonSections(sections: sections))
                },
                shownText: { _, _ in .fixed(shownText) },
                albums: { _, kind in
                    let rows = albums(kind)
                    return .fixed(
                        rows,
                        answers: answers,
                        sectionEnd: .listed(rows.count)
                    )
                },
                members: { _, _ in
                    .fixed(
                        members,
                        answers: answers,
                        sectionEnd: .members(
                            members.count,
                            discogs: membersDiscogs
                        )
                    )
                },
                works: { _ in
                    .fixed(
                        works,
                        answers: answers,
                        sectionEnd: worksShown.map(PersonSectionEnd.shown)
                    )
                }
            )
        }
    }
#endif
