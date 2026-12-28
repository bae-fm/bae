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
        /// `listing` gives its listing, `listedAlbums` and `listedWorks` the
        /// rows of each section they add to, and `wholeListDiscogsPage` where
        /// the Discogs data notice under a whole list of albums leads. Debug
        /// builds only.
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
            listedAlbums: [BridgePersonSectionKind: [BridgeListedAlbum]] = [:],
            listedWorks: [BridgeListedWork]? = nil,
            wholeListDiscogsPage: URL? = nil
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
                listedAlbums: fixedListedAlbums(
                    sections: sections,
                    listed: listedAlbums,
                    albums: albums,
                    discogsPage: wholeListDiscogsPage,
                    answers: answers
                ),
                listedWorks: { _ in
                    // A work's part is a row and no item of its own.
                    let rows = listedWorks ?? works.map { .credited(work: $0) }
                    return .fixed(
                        rows,
                        answers: answers,
                        sectionEnd: worksShown.map(PersonSectionEnd.shown)
                    )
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

        /// The albums of each section's list: what `listed` gives for the
        /// section, else the library's albums.
        private static func fixedListedAlbums(
            sections: [BridgePersonSection],
            listed: [BridgePersonSectionKind: [BridgeListedAlbum]],
            albums:
                @escaping @Sendable (BridgePersonSectionKind)
                -> [BridgeAlbumAppearance],
            discogsPage: URL?,
            answers: UnansweredCount
        )
            -> @Sendable (String, BridgeCataloguedSection)
            -> BridgeListQueries<BridgeListedAlbum>
        {
            { _, section in
                guard
                    let kind = sections.map(\.kind)
                        .first(where: { $0.catalogued == section })
                else {
                    fatalError("No fixed section \(section)")
                }
                // The library's albums are asked for whether or not the
                // catalogs add to them, so a caller that counts the reads
                // hears of this one.
                let held = albums(kind)
                    .map {
                        BridgeListedAlbum.held(album: $0)
                    }
                let rows = listed[kind] ?? held
                return .fixed(
                    rows,
                    answers: answers,
                    sectionEnd: .listedAlbums(rows.count, discogs: discogsPage)
                )
            }
        }
    }
#endif
