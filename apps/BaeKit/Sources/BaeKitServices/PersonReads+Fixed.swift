import BaeKit
import BaeKitStore

#if DEBUG
    import Foundation

    extension PersonReads {
        /// The reads of one person's page over fixed values, for shots and
        /// tests: each Albums or role section lists the tiles `albums` gives
        /// for it, Members and Member of list `members`, and the Works
        /// section lists `works`, of which the page shows as many as that
        /// section of `sections` says. Where the catalogs add to a page,
        /// `listing` gives its listing and `listed` the rows of each section
        /// they add to. Debug builds only.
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
            works: [BridgePersonWork] = [],
            listing: BridgePersonListing? = nil,
            listed: [BridgePersonSectionKind: [BridgeListedItem]] = [:]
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
                listing: { _, _ in
                    .fixed(listing ?? .ofLibrary(sections))
                },
                listed: fixedListed(
                    sections: sections,
                    listed: listed,
                    albums: albums,
                    works: works,
                    answers: answers
                ),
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

        /// The rows of each section's list: what `listed` gives for the
        /// section, else the library's albums or works.
        private static func fixedListed(
            sections: [BridgePersonSection],
            listed: [BridgePersonSectionKind: [BridgeListedItem]],
            albums:
                @escaping @Sendable (BridgePersonSectionKind)
                -> [BridgeAlbumAppearance],
            works: [BridgePersonWork],
            answers: UnansweredCount
        )
            -> @Sendable (String, BridgeCataloguedSection)
            -> BridgeListQueries<BridgeListedItem>
        {
            { _, section in
                guard
                    let shown = sections.first(where: {
                        $0.kind.catalogued == section
                    })
                else {
                    fatalError("No fixed section \(section)")
                }
                let isWorks = section == .works
                // The library's rows are asked for whether or not the
                // catalogs add to them, so a caller that counts the reads
                // hears of this one.
                let held: [BridgeListedItem] =
                    isWorks
                    ? works.map { .work(work: $0) }
                    : albums(shown.kind).map { .album(album: $0) }
                let rows = listed[shown.kind] ?? held
                return .fixed(
                    rows,
                    answers: answers,
                    sectionEnd: isWorks
                        ? .shown(Int(shown.shown))
                        : .listed(rows.count)
                )
            }
        }
    }
#endif
