import BaeKit
import Foundation

/// How a person board's content becomes what the page reads, with the counts
/// core hands over.
extension BoardPerson {
    /// The page of `name`: its header, the sections its albums, works and
    /// roles make, and its bio and links in English.
    static func page(_ name: String, _ content: Content) -> Page {
        var sections = Sections()
        sections.add(.members, people: content.members)
        sections.addAlbums(content)
        sections.add(.memberOf, people: content.memberOf)
        sections.addWorks(content, by: name)
        sections.addRoles(content)
        return Page(
            head: BridgePersonHead(
                personId: BoardLibrary.id(name),
                name: name,
                picture: content.noPicture ? nil : BoardArtwork.ref(name, type: .artist),
                alsoKnownAs: content.alsoKnownAs,
                linked: [],
                unlinked: []
            ),
            listing: BridgePersonListing(sections: sections.listed, notice: content.notice),
            shownText: shownText(content),
            albums: sections.albums,
            people: sections.people,
            membersDiscogs: membersDiscogs(fromDiscogs: content.membersFromDiscogs),
            works: sections.works
        )
    }

    /// The bio and links of `content`, as core shows them.
    private static func shownText(_ content: Content) -> BridgePersonShownText {
        BridgePersonShownText(
            bio: content.bio.map {
                BridgePersonBio(
                    text: $0,
                    source: content.bioFromDiscogs ? .discogs : .wikipedia
                )
            },
            links: content.links.isEmpty ? nil : content.links.map(link),
            discogsPage: content.bioFromDiscogs ? BoardDetails.discogsPage : nil
        )
    }

    /// Where the notice under the members or bands leads, when Discogs named
    /// them.
    private static func membersDiscogs(fromDiscogs: Bool) -> BridgeMembershipDiscogsPages {
        let page = fromDiscogs ? BoardDetails.discogsPage : nil
        return BridgeMembershipDiscogsPages(personPage: page, seeAll: page)
    }

    /// A link to `url`, which opens at once for the sites core opens at
    /// once.
    private static func link(_ link: (url: String, site: BridgeLinkSite)) -> BridgeWebLink {
        let atOnce: Bool
        switch link.site {
        case .wikipedia, .wikidata, .discogs, .musicBrainz: atOnce = true
        default: atOnce = false
        }
        return BridgeWebLink(url: link.url, site: link.site, opensAtOnce: atOnce)
    }

    /// A page's sections in the page's order, each with the rows of its list.
    /// A section with nothing to list is left out.
    private struct Sections {
        var listed: [BridgeListedSection] = []
        var people: [BridgeMembershipSection: [BridgePersonMember]] = [:]
        var albums: [BridgeCataloguedSection: [BridgeListedAlbum]] = [:]
        var works: [BridgeListedWork] = []

        mutating func add(
            _ section: BridgeMembershipSection,
            people members: [BridgePersonMember]
        ) {
            guard !members.isEmpty else { return }
            let kind: BridgePersonSectionKind =
                switch section {
                case .members: .members
                case .memberOf: .memberOf
                }
            listed.append(Self.section(kind, count: members.count))
            people[section] = members
        }

        mutating func addAlbums(_ content: Content) {
            guard !content.albums.isEmpty || !content.lackedAlbums.isEmpty else { return }
            // A tile of *Albums* shows its year alone, so its albums name no
            // artist.
            let held = content.albums.map { album in
                var own = album
                own.displayArtistLine = nil
                return own
            }
            add(
                .albums,
                held: held,
                lacked: content.lackedAlbums,
                count: content.albumCount,
                inLibrary: content.albumsHeld,
                discogsPage: content.albumsFromDiscogs ? BoardDetails.discogsPage : nil
            )
        }

        mutating func addRoles(_ content: Content) {
            for (role, rows) in content.roles {
                add(
                    .role(
                        heading: BridgeCreditRole.word(role),
                        role: BridgePersonRoleKey(role: role.lowercased(), roleWords: nil)
                    ),
                    held: rows,
                    lacked: content.lackedRoles[role] ?? [],
                    count: content.roleCounts[role],
                    inLibrary: content.rolesHeld[role]
                )
            }
        }

        /// The works the library's credits list, each by `composer` with a
        /// part set in under its work, then the ones the library lacks.
        mutating func addWorks(_ content: Content, by composer: String) {
            works =
                content.works.enumerated().map { Self.credited($1, at: $0, by: composer) }
                + content.lackedWorks.map { .lacked(item: Self.item($0, cover: nil)) }
            guard !works.isEmpty else { return }
            // Core counts the works, and shows the rows of the first five of
            // them, the parts beneath each included.
            let heads = works.indices.filter { !Self.isPart(works[$0]) }
            let count = content.workCount ?? heads.count
            let heldWorks = content.works.filter { !$0.part }.count
            listed.append(
                Self.section(
                    .works,
                    count: count,
                    held: content.worksHeld ?? (content.lackedWorks.isEmpty ? count : heldWorks),
                    shown: heads.count > 5 ? heads[5] : works.count
                )
            )
        }

        /// The section of albums `kind`, which lists the albums the library
        /// holds and then the ones it lacks, each of those with the cover its
        /// title names: `count` albums, of which the library holds
        /// `inLibrary`, or the ones listed when nil.
        private mutating func add(
            _ kind: BridgePersonSectionKind,
            held: [BridgeAlbumAppearance],
            lacked: [Lacked],
            count: Int?,
            inLibrary: Int?,
            discogsPage: URL? = nil
        ) {
            guard case .catalogued(let catalogued) = kind.source else {
                preconditionFailure("a section of albums is one the catalogs add to")
            }
            let rows: [BridgeListedAlbum] =
                held.map { .held(album: $0) }
                + lacked.map { .lacked(item: Self.item($0, cover: $0.title)) }
            albums[catalogued] = rows
            let count = count ?? rows.count
            listed.append(
                Self.section(
                    kind,
                    count: count,
                    held: inLibrary ?? (lacked.isEmpty ? count : held.count),
                    discogsPage: discogsPage
                )
            )
        }

        private static func credited(_ work: Work, at index: Int, by composer: String)
            -> BridgeListedWork
        {
            .credited(
                work: BridgePersonWork(
                    id: Int64(index),
                    work: BridgeWorkSummary(
                        workId: BoardLibrary.id(work.title),
                        title: work.title,
                        composerNames: composer,
                        representativeCover: BoardArtwork.ref(work.cover)
                    ),
                    part: work.part,
                    pageWorkId: BoardLibrary.id(work.title)
                )
            )
        }

        private static func item(_ lacked: Lacked, cover: String?) -> BridgeLackedItem {
            BridgeLackedItem(
                id: BoardLibrary.id(lacked.title),
                title: lacked.title,
                year: lacked.year,
                credit: lacked.credit,
                coverUrl: cover
            )
        }

        private static func isPart(_ row: BridgeListedWork) -> Bool {
            if case .credited(let work) = row {
                work.part
            }
            else {
                false
            }
        }

        /// A section of `count` rows that shows the first five before See
        /// all, as core hands it over, of which the library holds `held`,
        /// each when nil.
        private static func section(
            _ kind: BridgePersonSectionKind,
            count: Int,
            held: Int? = nil,
            shown: Int? = nil,
            discogsPage: URL? = nil
        ) -> BridgeListedSection {
            BridgeListedSection(
                kind: kind,
                count: UInt64(count),
                held: UInt64(held ?? count),
                shown: UInt64(shown ?? min(count, 5)),
                most: 5,
                showsSeeAll: count > 5,
                discogsPage: discogsPage
            )
        }
    }
}
