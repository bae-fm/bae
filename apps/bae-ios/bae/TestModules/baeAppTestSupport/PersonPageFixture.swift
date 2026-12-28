import BaeKit
import BaeKitServices
import FakeCore
import Foundation

enum PersonPageFixture {
    static let artistId = "brennil-arvethe"
    static let artist = "Brennil Arvethe"
    static let composerId = "idrava-pellint"
    static let composer = "Idrava Pellint"
    static let memberId = "rellun-tassar"
    static let member = "Rellun Tassar"
    static let otherName = "Brennil Arvethe Trio"
    static let revisedName = "Brennil Arvethe Ensemble"
    static let catalogName = "Brennil of Arvethe"
    static let bio = BridgePersonBio(
        text: Array(
            repeating:
                "Brennil Arvethe records tabletop percussion in a workshop beside the northern inlet.",
            count: 7
        )
        .joined(separator: " "),
        source: .wikipedia
    )
    static let website = BridgeWebLink(
        url: "https://example.test/ensemble",
        site: .website,
        opensAtOnce: false
    )
    static let catalogRecord = BridgeLinkedRecord(
        catalog: .musicBrainz,
        recordId: "arvethe-ensemble",
        url: "https://musicbrainz.org/artist/arvethe-ensemble"
    )
    static let catalogLink = BridgeWebLink(
        url: catalogRecord.url,
        site: .musicBrainz,
        opensAtOnce: true
    )
    static let sourceAddress = "https://example.test/arvethe.png"
    static let sourceBio = "A workshop recording ensemble."
    static let pageAlbum = AlbumPageFixture.page()
    static let wholeListAlbum = BridgeAlbumAppearance(
        album: BridgeAlbum(
            id: "silt-etchings",
            title: "Silt Etchings",
            year: 2013,
            isCompilation: false,
            artistLine: .named(artist),
            primaryReleaseId: "silt-etchings-release",
            cover: nil
        ),
        primaryReleaseUnplayable: false,
        displayArtistLine: .named(artist)
    )
    static let listedAlbums = [
        pageAlbum.appearance, FakeAlbumPage.twelveDiscs.appearance, wholeListAlbum,
    ]
    /// Six albums of the artist's, one more than the page shows, so that See
    /// all lists the last of them alone.
    static let longListAlbums =
        [pageAlbum.appearance, FakeAlbumPage.twelveDiscs.appearance]
        + ["Kelp Loom", "Slate Orrery", "Marsh Cartography"].map(album)
        + [wholeListAlbum]

    private static func album(_ title: String) -> BridgeAlbumAppearance {
        var album = wholeListAlbum
        album.album.id = title
        album.album.title = title
        return album
    }
    static let work = AlbumPageFixture.work
    static let part = BridgeWorkSummary(
        workId: "survey-outward",
        title: "Outward Traverse",
        composerNames: composer,
        representativeCover: nil
    )

    static func browse(_ list: BridgeAlbumsList) -> BridgeAlbumsListRows {
        switch list {
        case .albumGrid: .albums(rows: listedAlbums)
        case .artists:
            .artists(rows: [
                BridgeArtistSummary(
                    personId: artistId,
                    name: artist,
                    countLine: BridgeCountLabel(key: "core.library.album_count", count: 3),
                    image: nil
                )
            ])
        case .composers:
            .composers(rows: [
                BridgeComposerSummary(
                    personId: composerId,
                    name: composer,
                    countLine: BridgeCountLabel(key: "core.library.work_count", count: 1),
                    image: nil
                )
            ])
        }
    }

    static func head(
        _ id: String,
        _ name: String,
        aliases: [BridgeOtherName]? = nil,
        linked: [BridgeLinkedRecord] = [],
        unlinked: [BridgeLookupCatalog] = []
    ) -> BridgePersonHead {
        BridgePersonHead(
            personId: id,
            name: name,
            picture: nil,
            alsoKnownAs: aliases,
            linked: linked,
            unlinked: unlinked
        )
    }

    static let artistHead = head(
        artistId,
        artist,
        aliases: [BridgeOtherName(key: "arvethe-trio", name: otherName)],
        unlinked: [.musicBrainz, .discogs]
    )
    static let composerHead = head(composerId, composer)
    static let memberHead = head(memberId, member)
    static let emptyText = BridgePersonShownText(bio: nil, links: [], discogsPage: nil)
    static let members = [
        BridgePersonMember(personId: memberId, name: member, picture: nil, instruments: ["Piano"])
    ]

    static let artistPage = FakePerson(
        head: artistHead,
        sections: [
            BridgeListedSection.ofLibrary(
                kind: .albums,
                count: 3,
                shown: 3,
                most: 5,
                showsSeeAll: false
            ),
            BridgeListedSection.ofLibrary(
                kind: .members,
                count: 1,
                shown: 1,
                most: 5,
                showsSeeAll: false
            ),
        ],
        shownText: BridgePersonShownText(
            bio: bio,
            links: [website, catalogLink],
            discogsPage: nil
        ),
        albums: [.albums: listedAlbums],
        members: [.members: members]
    )
    static let artistWithAlbums = FakePerson(
        head: artistHead,
        sections: [
            BridgeListedSection.ofLibrary(
                kind: .albums,
                count: 6,
                shown: 5,
                most: 5,
                showsSeeAll: true
            )
        ],
        shownText: emptyText,
        albums: [.albums: longListAlbums]
    )
    static let composerPage = FakePerson(
        head: composerHead,
        sections: [
            BridgeListedSection.ofLibrary(
                kind: .works,
                count: 1,
                shown: 2,
                most: 5,
                showsSeeAll: false
            )
        ],
        shownText: emptyText,
        works: [
            BridgePersonWork(id: 1, work: work, part: false, pageWorkId: work.workId),
            BridgePersonWork(id: 2, work: part, part: true, pageWorkId: work.workId),
        ]
    )
    static let memberPage = FakePerson(
        head: memberHead,
        shownText: emptyText
    )
    static let composerHeader = FakePerson(
        head: composerHead,
        shownText: emptyText
    )
    static let candidate = BridgeMergeCandidate(
        found: BridgeArtistSearchResult(
            artist: BridgeExistingPerson(
                personId: memberId,
                name: member,
                sortName: nil,
                musicbrainzArtistId: nil,
                discogsArtistId: nil
            ),
            image: nil,
            matchedOtherName: nil,
            says: nil
        ),
        sections: [.members]
    )
}

extension PersonPageFixture {
    static let pictures = BridgePersonPictures(
        pictures: [
            BridgePersonPicture(
                pictureId: "studio-portrait",
                image: nil,
                isMain: true,
                originUrl: nil,
                discogsPage: nil
            ),
            BridgePersonPicture(
                pictureId: "stage-portrait",
                image: nil,
                isMain: false,
                originUrl: nil,
                discogsPage: nil
            ),
        ],
        count: 2
    )
    static let sources = BridgePersonSourcePictures(
        sections: [
            BridgePictureSection(
                source: .commons,
                state: .pictures(
                    pictures: [BridgeSourcePicture(url: sourceAddress, kept: false)],
                    count: 1,
                    discogsPage: nil
                )
            )
        ],
        asking: nil,
        unreachable: nil
    )
    /// One picture of Discogs', in a section whose notice opens `page`.
    static func discogsSources(page: URL) -> BridgePersonSourcePictures {
        BridgePersonSourcePictures(
            sections: [
                BridgePictureSection(
                    source: .discogs,
                    state: .pictures(
                        pictures: [BridgeSourcePicture(url: sourceAddress, kept: false)],
                        count: 1,
                        discogsPage: page
                    )
                )
            ],
            asking: nil,
            unreachable: nil
        )
    }
    static let menus = BridgeLinkedSourceMenus(
        name: BridgeTextMenu(
            rows: [
                BridgeTextMenuRow(source: .musicBrainz, state: .gives(value: revisedName))
            ],
            unreachable: nil,
            musicbrainzBusy: false,
            discogsPage: nil
        ),
        bio: BridgeTextMenu(
            rows: [
                BridgeTextMenuRow(source: .wikipedia, state: .gives(value: sourceBio))
            ],
            unreachable: nil,
            musicbrainzBusy: false,
            discogsPage: nil
        ),
        links: BridgeLinksMenu(
            rows: [
                BridgeLinksMenuRow(source: .musicBrainz, state: .gives(value: [website.url]))
            ],
            unreachable: nil,
            musicbrainzBusy: false,
            discogsPage: nil
        )
    )

    static let mergePreview = BridgeMergePreview(
        first: BridgeMergePerson(
            head: artistHead,
            sections: [BridgeMergeSection(kind: .albums, count: 2)]
        ),
        second: BridgeMergePerson(
            head: memberHead,
            sections: [BridgeMergeSection(kind: .members, count: 1)]
        ),
        merged: BridgeMergedPage(
            picture: nil,
            sections: [
                BridgeMergeSection(kind: .albums, count: 2),
                BridgeMergeSection(kind: .members, count: 1),
            ]
        )
    )

    /// The artist's editor. `discogsPage` is the page of the Discogs record
    /// core gives with the text and the menus, which then offer a Discogs bio,
    /// and `searchPage` the one a catalog's search answers with. The menus of
    /// a person who links no record (`linked` false) have no source.
    @MainActor
    static func editor(discogsPage: URL? = nil, searchPage: URL? = nil, linked: Bool = true)
        -> FakePersonEditor
    {
        let match = BridgeCatalogArtistMatch(
            recordId: catalogRecord.recordId,
            name: catalogName,
            says: .musicBrainz(
                disambiguation: "Percussion ensemble",
                kind: nil,
                country: nil,
                begin: nil,
                end: nil
            )
        )
        var linkedMenus = menus
        if let discogsPage {
            linkedMenus.bio.rows.append(
                BridgeTextMenuRow(source: .discogs, state: .gives(value: discogsBio))
            )
            linkedMenus.bio.discogsPage = discogsPage
        }
        let sources: BridgePersonSourceMenus =
            linked ? .linked(menus: linkedMenus) : .noLinkedRecord
        return FakePersonEditor(
            text: { editText($0, discogsPage: discogsPage) },
            sourceMenus: { [sources] _ in sources },
            sourceImage: AlbumGalleryFixture.bytes,
            catalog: [
                artist: .found(matches: [], selectedRecordId: nil, discogsPage: nil),
                "Arvethe": .found(
                    matches: [match],
                    selectedRecordId: match.recordId,
                    discogsPage: searchPage
                ),
            ],
            editedHead: head(artistId, revisedName),
            linkedHead: head(artistId, artist, linked: [catalogRecord]),
            mergedHead: head(artistId, member)
        )
    }

    static let discogsBio = "A bio from Discogs."

    /// The editor's text, whose name came from Discogs once core gives the
    /// record's `discogsPage`.
    private static func editText(_ language: String?, discogsPage: URL?) -> BridgePersonEditText {
        let language = language ?? "en"
        return BridgePersonEditText(
            nameSource: discogsPage == nil ? nil : .discogs,
            linksSource: nil,
            language: language,
            bio: language == "sv"
                ? BridgePersonBio(text: "En ensemble från norra kusten.", source: .wikipedia) : bio,
            links: [website],
            languages: [
                BridgeEditLanguage(tag: "en", name: "English", selected: language == "en"),
                BridgeEditLanguage(tag: "sv", name: "Svenska", selected: language == "sv"),
            ],
            discogsPage: discogsPage
        )
    }
}
