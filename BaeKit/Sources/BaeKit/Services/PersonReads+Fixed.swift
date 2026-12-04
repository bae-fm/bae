#if DEBUG
    import Foundation

    extension PersonReads {
        /// The reads of one person's page over fixed values, for shots and
        /// tests: each Albums or role section lists the tiles `albums` gives
        /// for it, Members and Member of list `members`, and the Works
        /// section lists `works`; `answers` counts the reads not yet
        /// answered. Debug builds only.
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
            works: [BridgePersonWork] = [],
            answers: UnansweredCount = UnansweredCount()
        ) -> PersonReads {
            PersonReads(
                head: {
                    .fixed(answers: answers) { id in
                        id == head.artistId ? head : nil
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
                    .fixed(works, answers: answers)
                }
            )
        }
    }
#endif
