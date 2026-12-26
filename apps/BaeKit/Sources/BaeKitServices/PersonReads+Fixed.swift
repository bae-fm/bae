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
                links: nil
            ),
            albums:
                @escaping @Sendable (BridgePersonSectionKind)
                -> [BridgeAlbumAppearance] = { _ in [] },
            members: [BridgePersonMember] = [],
            works: [BridgePersonWork] = []
        ) -> PersonReads {
            let answers = UnansweredCount()
            let worksShown = sections.first { $0.kind == .works }
                .map { Int($0.shown) }
            return PersonReads(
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
                    .fixed(albums(kind), answers: answers)
                },
                members: { _, _ in
                    .fixed(members, answers: answers)
                },
                works: { _ in
                    .fixed(works, answers: answers, pageShown: worksShown)
                }
            )
        }
    }
#endif
