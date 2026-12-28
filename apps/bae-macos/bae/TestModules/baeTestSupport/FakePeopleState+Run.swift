import BaeKit
import FakeCore

extension FakePeopleState {
    /// The people the Mac window tests run on, beside `runLibrary`'s albums:
    /// "Artist", who has every album of the library, and the composers
    /// "Composer 01" and "Composer 02", who each have one work. The artist
    /// links no catalog record, so the editor offers Link for both catalogs.
    /// The merge sheet's field finds the two composers, and merging the artist
    /// with either previews the page they become.
    static func runLibrary(albums: [FakeAlbumPage]) -> FakePeopleState {
        let artist = albumArtist("Artist", albums: albums.map(\.appearance))
        let composers = ["Composer 01", "Composer 02"].enumerated()
            .map { index, name in
                person(
                    name,
                    sections: [
                        BridgeListedSection.ofLibrary(
                            kind: .works,
                            count: 1,
                            shown: 1,
                            most: 5,
                            showsSeeAll: false
                        )
                    ],
                    works: [work(number: index + 1, composer: name)]
                )
            }
        return FakePeopleState(
            artists: [
                summary(
                    of: artist,
                    key: "core.library.album_count",
                    count: UInt64(albums.count)
                )
            ],
            composers: composers.map {
                summary(of: $0, key: "core.library.work_count", count: 1)
            },
            persons: [artist] + composers,
            mergeCandidates: composers.map(mergeCandidate),
            mergePreviews: composers.map {
                mergePreview(artist: artist, other: $0)
            },
            catalogMatches: [
                .musicBrainz: [
                    BridgeCatalogArtistMatch(
                        recordId: "mb-artist-1",
                        name: "Artist",
                        says: .musicBrainz(
                            disambiguation: "the test group",
                            kind: nil,
                            country: nil,
                            begin: nil,
                            end: nil
                        )
                    )
                ]
            ]
        )
    }

    /// An artist's page of `albums`, which it lists as core orders them: by
    /// year, an unknown year last, then title and id.
    static func albumArtist(
        _ name: String,
        albums: [BridgeAlbumAppearance]
    ) -> FakePerson {
        let inPageOrder = albums.sorted {
            (
                $0.album.year ?? .max, $0.album.title, $0.album.id
            ) < ($1.album.year ?? .max, $1.album.title, $1.album.id)
        }
        let count = UInt64(albums.count)
        return person(
            name,
            sections: [
                BridgeListedSection.ofLibrary(
                    kind: .albums,
                    count: count,
                    shown: min(count, 12),
                    most: 12,
                    showsSeeAll: count > 12
                )
            ],
            albums: [.albums: inPageOrder]
        )
    }

    static func personId(_ name: String) -> String {
        "person-" + name.lowercased().replacingOccurrences(of: " ", with: "-")
    }

    private static func person(
        _ name: String,
        sections: [BridgeListedSection],
        albums: [BridgePersonSectionKind: [BridgeAlbumAppearance]] = [:],
        works: [BridgePersonWork] = []
    ) -> FakePerson {
        FakePerson(
            head: BridgePersonHead(
                personId: personId(name),
                name: name,
                picture: nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: [.musicBrainz, .discogs]
            ),
            sections: sections,
            albums: albums,
            works: works
        )
    }

    private static func work(number: Int, composer: String) -> BridgePersonWork
    {
        let id = "work-0\(number)"
        return BridgePersonWork(
            id: Int64(number),
            work: BridgeWorkSummary(
                workId: id,
                title: "Work 0\(number)",
                composerNames: composer,
                representativeCover: nil
            ),
            part: false,
            pageWorkId: id
        )
    }

    static func summary<Summary>(
        of person: FakePerson,
        key: String,
        count: UInt64
    ) -> Summary where Summary: PeopleSummary {
        Summary(
            personId: person.personId,
            name: person.head.name,
            countLine: BridgeCountLabel(key: key, count: count),
            image: nil
        )
    }

    private static func mergeCandidate(_ person: FakePerson)
        -> BridgeMergeCandidate
    {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: person.personId,
                    name: person.head.name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: nil,
                matchedOtherName: nil,
                says: nil
            ),
            sections: person.sections.map(\.kind)
        )
    }

    private static func mergePreview(artist: FakePerson, other: FakePerson)
        -> BridgeMergePreview
    {
        func counted(_ person: FakePerson) -> [BridgeMergeSection] {
            person.sections.map {
                BridgeMergeSection(kind: $0.kind, count: $0.count)
            }
        }
        return BridgeMergePreview(
            first: BridgeMergePerson(
                head: artist.head,
                sections: counted(artist)
            ),
            second: BridgeMergePerson(
                head: other.head,
                sections: counted(other)
            ),
            merged: BridgeMergedPage(
                picture: nil,
                sections: counted(artist) + counted(other)
            )
        )
    }
}

/// The artist and composer rows, which differ in their type and nothing else.
protocol PeopleSummary {
    init(
        personId: String,
        name: String,
        countLine: BridgeCountLabel,
        image: BridgeImageRef?
    )
}

extension BridgeArtistSummary: PeopleSummary {}
extension BridgeComposerSummary: PeopleSummary {}
