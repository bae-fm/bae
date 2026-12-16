import BaeKit
import BaeKitServices
import FakeCore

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
    static let emptyText = BridgePersonShownText(bio: nil, links: [])
    static let members = [
        BridgePersonMember(personId: memberId, name: member, picture: nil, instruments: ["Piano"])
    ]

    static let artistPage = FakePerson(
        head: artistHead,
        shownText: BridgePersonShownText(bio: bio, links: [website, catalogLink]),
        sections: [
            BridgePersonSection(kind: .albums, count: 3, shown: 2, showsSeeAll: true),
            BridgePersonSection(kind: .members, count: 1, shown: 1, showsSeeAll: false),
        ],
        albums: [.albums: listedAlbums],
        members: [.members: members]
    )
    static let artistWithAlbums = FakePerson(
        head: artistHead,
        shownText: emptyText,
        sections: [
            BridgePersonSection(kind: .albums, count: 3, shown: 2, showsSeeAll: true)
        ],
        albums: [.albums: listedAlbums]
    )
    static let composerPage = FakePerson(
        head: composerHead,
        shownText: emptyText,
        sections: [
            BridgePersonSection(kind: .works, count: 1, shown: 2, showsSeeAll: false)
        ],
        works: [
                BridgePersonWork(id: 1, work: work, part: false, pageWorkId: work.workId),
                BridgePersonWork(id: 2, work: part, part: true, pageWorkId: work.workId),
        ]
    )
    static let memberPage = FakePerson(
        head: memberHead,
        shownText: emptyText,
        sections: []
    )
    static let composerHeader = FakePerson(
        head: composerHead,
        shownText: emptyText,
        sections: []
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

    static let pictures = BridgePersonPictures(
        pictures: [
            BridgePersonPicture(
                pictureId: "studio-portrait",
                image: nil,
                isMain: true,
                originUrl: nil
            ),
            BridgePersonPicture(
                pictureId: "stage-portrait",
                image: nil,
                isMain: false,
                originUrl: nil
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
                    count: 1
                )
            )
        ],
        asking: nil,
        unreachable: nil
    )
    static let menus = BridgePersonSourceMenus(
        name: BridgeTextMenu(
            rows: [
                BridgeTextMenuRow(source: .musicBrainz, state: .gives(value: revisedName))
            ],
            unreachable: nil
        ),
        bio: BridgeTextMenu(
            rows: [
                BridgeTextMenuRow(source: .wikipedia, state: .gives(value: sourceBio))
            ],
            unreachable: nil
        ),
        links: BridgeLinksMenu(
            rows: [
                BridgeLinksMenuRow(source: .musicBrainz, state: .gives(value: [website.url]))
            ],
            unreachable: nil
        )
    )

    @MainActor
    static func editor() -> FakePersonEditor {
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
        return FakePersonEditor(
            text: editText,
            pictures: pictures,
            sourceMenus: menus,
            sourcePictures: sources,
            sourceImage: AlbumGalleryFixture.bytes(),
            catalog: [
                artist: .found(matches: [], selectedRecordId: nil),
                "Arvethe": .found(matches: [match], selectedRecordId: match.recordId),
            ],
            mergePreview: BridgeMergePreview(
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
            ),
            editedHead: head(artistId, revisedName),
            linkedHead: head(artistId, artist, linked: [catalogRecord]),
            mergedHead: head(artistId, member)
        )
    }

    private static func editText(_ language: String?) -> BridgePersonEditText {
        let language = language ?? "en"
        return BridgePersonEditText(
            nameSource: nil,
            linksSource: nil,
            language: language,
            bio: language == "sv"
                ? BridgePersonBio(text: "En ensemble från norra kusten.", source: .wikipedia) : bio,
            links: [website],
            languages: [
                BridgeEditLanguage(tag: "en", name: "English", selected: language == "en"),
                BridgeEditLanguage(tag: "sv", name: "Svenska", selected: language == "sv"),
            ]
        )
    }
}
