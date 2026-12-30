import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Foundation

@testable import MacServices
@testable import ReleaseEditing

/// Fixtures for the Find online pane: its identify verdicts, its
/// typed-search runs, and the signals behind both.
extension PreviewData {
    // MARK: - Album cards

    /// Two pressings of one album, the later one carried by both sources.
    public static let exactPressings: [BridgePressing] = [
        BridgePressing(
            releases: [
                BridgeMetadataResult(
                    source: .musicBrainz,
                    releaseId: "rel-123",
                    year: 1988,
                    facts: PreviewData.pressingFacts(
                        country: "US",
                        media: PreviewData.media(.cd)
                    ),
                    barcodes: [],
                    sourceGroupId: "group-preview"
                )
            ],
            labels: [
                BridgeEditionLabel(
                    name: "Label Name",
                    catalogNumbers: ["1871-2"]
                )
            ],
            pick: BridgePressingLink(
                record: BridgeLookupRef(
                    catalog: .musicBrainz,
                    key: "rel-123"
                ),
                partners: []
            ),
            agreements: BridgeAgreements(
                discId: true,
                barcode: false,
                catalog: true,
                label: true,
                year: true,
                country: false,
                notes: nil
            )
        ),
        BridgePressing(
            releases: [
                BridgeMetadataResult(
                    source: .musicBrainz,
                    releaseId: "rel-456",
                    year: 1996,
                    facts: PreviewData.pressingFacts(
                        country: "US",
                        media: PreviewData.media(.cd)
                    ),
                    barcodes: ["0123456789012"],
                    sourceGroupId: "group-preview"
                ),
                BridgeMetadataResult(
                    source: .discogs,
                    releaseId: "rel-456-d",
                    year: 1996,
                    facts: PreviewData.pressingFacts(
                        country: "US",
                        media: PreviewData.media(.cd),
                        status: .promotion,
                        discogsDetails: [.reissue]
                    ),
                    barcodes: ["0123456789012"],
                    sourceGroupId: "master-6"
                ),
            ],
            labels: [
                BridgeEditionLabel(
                    name: "Label Name",
                    catalogNumbers: ["6006-2"]
                )
            ],
            pick: BridgePressingLink(
                record: BridgeLookupRef(
                    catalog: .musicBrainz,
                    key: "rel-456"
                ),
                partners: [
                    BridgeLookupRef(
                        catalog: .discogs,
                        key: "rel-456-d"
                    )
                ]
            ),
            agreements: BridgeAgreements(
                discId: false,
                barcode: true,
                catalog: false,
                label: false,
                year: false,
                country: false,
                notes: nil
            )
        ),
    ]

    private static let discogsPageOfAlbum6 = PreviewData.web(
        "https://www.discogs.com/master/master-6"
    )
    private static let discogsPageOfAlbum7 = PreviewData.web(
        "https://www.discogs.com/master/master-7"
    )

    public static let searchGroupExactBridge = BridgeReleaseGroup(
        id: "group-preview",
        titles: ["Album Title"],
        artists: [.named("Artist Name")],
        coverArt: nil,
        sources: [
            BridgeReleaseGroupSource(
                source: .musicBrainz,
                groupUrl:
                    PreviewData.web(
                        "https://musicbrainz.org/release-group/group-preview"
                    ),
                albumLinksUnread: false
            ),
            BridgeReleaseGroupSource(
                source: .discogs,
                groupUrl: discogsPageOfAlbum6,
                albumLinksUnread: false
            ),
        ],
        sections: [
            BridgePressingSection(
                album: nil,
                pressings: exactPressings,
                narrowedOut: [],
                offersRows: true,
                discogsPage: discogsPageOfAlbum6,
                discogsPageWithNarrowedOut: discogsPageOfAlbum6
            )
        ],
        offersRows: true
    )

    public static let searchGroupExact = ReleaseGroup(
        bridge: searchGroupExactBridge,
        reportingTo: BugReports(RecordingBugReporter())
    )

    /// Two distinct albums — the typed-search results state.
    static let searchGroupsManualBridge: [BridgeReleaseGroup] = [
        BridgeReleaseGroup(
            id: "grp-1",
            titles: ["Album Title One"],
            artists: [.named("Artist Name")],
            coverArt: nil,
            sources: [
                BridgeReleaseGroupSource(
                    source: .musicBrainz,
                    groupUrl:
                        PreviewData.web(
                            "https://musicbrainz.org/release-group/grp-1"
                        ),
                    albumLinksUnread: false
                )
            ],
            sections: [
                BridgePressingSection(
                    album: nil,
                    pressings: [
                        BridgePressing(
                            releases: [
                                BridgeMetadataResult(
                                    source: .musicBrainz,
                                    releaseId: "rel-aaa",
                                    year: 1996,
                                    facts: PreviewData.pressingFacts(
                                        country: "US",
                                        media: PreviewData.media(.cd)
                                    ),
                                    barcodes: ["0123456789012"],
                                    sourceGroupId: "grp-1"
                                )
                            ],
                            labels: [
                                BridgeEditionLabel(
                                    name: "Label Name",
                                    catalogNumbers: ["6006-2"]
                                )
                            ],
                            pick: BridgePressingLink(
                                record: BridgeLookupRef(
                                    catalog: .musicBrainz,
                                    key: "rel-aaa"
                                ),
                                partners: []
                            )
                        ),
                        BridgePressing(
                            releases: [
                                BridgeMetadataResult(
                                    source: .musicBrainz,
                                    releaseId: "rel-bbb",
                                    year: 1996,
                                    facts: PreviewData.pressingFacts(
                                        country: "JP",
                                        media: PreviewData.media(.cd)
                                    ),
                                    barcodes: [],
                                    sourceGroupId: "grp-1"
                                )
                            ],
                            labels: [
                                BridgeEditionLabel(
                                    name: "Another Label",
                                    catalogNumbers: ["AL-1234"]
                                )
                            ],
                            pick: BridgePressingLink(
                                record: BridgeLookupRef(
                                    catalog: .musicBrainz,
                                    key: "rel-bbb"
                                ),
                                partners: []
                            )
                        ),
                    ],
                    narrowedOut: [],
                    offersRows: true,
                    discogsPage: nil,
                    discogsPageWithNarrowedOut: nil
                )
            ],
            offersRows: true
        ),
        BridgeReleaseGroup(
            id: "grp-2",
            titles: ["Album Title One (Remaster)"],
            artists: [.named("Artist Name")],
            coverArt: nil,
            sources: [
                BridgeReleaseGroupSource(
                    source: .musicBrainz,
                    groupUrl:
                        PreviewData.web(
                            "https://musicbrainz.org/release-group/grp-2"
                        ),
                    albumLinksUnread: false
                ),
                BridgeReleaseGroupSource(
                    source: .discogs,
                    groupUrl: discogsPageOfAlbum7,
                    albumLinksUnread: false
                ),
            ],
            sections: [
                BridgePressingSection(
                    album: nil,
                    pressings: [
                        BridgePressing(
                            releases: [
                                BridgeMetadataResult(
                                    source: .musicBrainz,
                                    releaseId: "rel-ccc",
                                    year: 2005,
                                    facts: PreviewData.pressingFacts(
                                        region: .europe,
                                        media: PreviewData.media(.cd)
                                    ),
                                    barcodes: ["0123456789029"],
                                    sourceGroupId: "grp-2"
                                ),
                                BridgeMetadataResult(
                                    source: .discogs,
                                    releaseId: "rel-ddd",
                                    year: 2005,
                                    facts: PreviewData.pressingFacts(
                                        region: .europe,
                                        media: PreviewData.media(.cd),
                                        discogsDetails: [
                                            .reissue, .remastered,
                                        ]
                                    ),
                                    barcodes: ["0123456789029"],
                                    sourceGroupId: "master-7"
                                ),
                            ],
                            labels: [
                                BridgeEditionLabel(
                                    name: "Reissue Records",
                                    catalogNumbers: ["RR-500"]
                                )
                            ],
                            pick: BridgePressingLink(
                                record: BridgeLookupRef(
                                    catalog: .musicBrainz,
                                    key: "rel-ccc"
                                ),
                                partners: [
                                    BridgeLookupRef(
                                        catalog: .discogs,
                                        key: "rel-ddd"
                                    )
                                ]
                            )
                        )
                    ],
                    narrowedOut: [],
                    offersRows: true,
                    discogsPage: discogsPageOfAlbum7,
                    discogsPageWithNarrowedOut: discogsPageOfAlbum7
                )
            ],
            offersRows: true
        ),
    ]

    /// One card per album when the Disc ID and the barcode share none.
    static let discidOnlyGroup = BridgeReleaseGroup(
        id: "group-disc",
        titles: ["Album Title"],
        artists: [.named("Artist Name")],
        coverArt: nil,
        sources: [
            BridgeReleaseGroupSource(
                source: .musicBrainz,
                groupUrl:
                    PreviewData.web(
                        "https://musicbrainz.org/release-group/group-disc"
                    ),
                albumLinksUnread: false
            )
        ],
        sections: [
            BridgePressingSection(
                album: nil,
                pressings: [
                    BridgePressing(
                        releases: [
                            BridgeMetadataResult(
                                source: .musicBrainz,
                                releaseId: "rel-disc-1",
                                year: 1996,
                                facts: PreviewData.pressingFacts(
                                    country: "US",
                                    media: PreviewData.media(.cd)
                                ),
                                barcodes: [],
                                sourceGroupId: "group-disc"
                            )
                        ],
                        labels: [
                            BridgeEditionLabel(
                                name: "Label A",
                                catalogNumbers: ["AAA-001"]
                            )
                        ],
                        pick: BridgePressingLink(
                            record: BridgeLookupRef(
                                catalog: .musicBrainz,
                                key: "rel-disc-1"
                            ),
                            partners: []
                        ),
                        agreements: BridgeAgreements(
                            discId: true,
                            barcode: false,
                            catalog: false,
                            label: false,
                            year: true,
                            country: false,
                            notes: nil
                        )
                    )
                ],
                narrowedOut: [],
                offersRows: true,
                discogsPage: nil,
                discogsPageWithNarrowedOut: nil
            )
        ],
        offersRows: true
    )

    static let barcodeOnlyGroup = BridgeReleaseGroup(
        id: "group-bar",
        titles: ["Other Album Title"],
        artists: [.named("Artist Name")],
        coverArt: nil,
        sources: [
            BridgeReleaseGroupSource(
                source: .musicBrainz,
                groupUrl: PreviewData.web(
                    "https://musicbrainz.org/release-group/group-bar"
                ),
                albumLinksUnread: false
            )
        ],
        sections: [
            BridgePressingSection(
                album: nil,
                pressings: [
                    BridgePressing(
                        releases: [
                            BridgeMetadataResult(
                                source: .musicBrainz,
                                releaseId: "rel-bar-1",
                                year: 2001,
                                facts: PreviewData.pressingFacts(
                                    country: "JP",
                                    media: PreviewData.media(.cd)
                                ),
                                barcodes: [],
                                sourceGroupId: "group-bar"
                            )
                        ],
                        labels: [
                            BridgeEditionLabel(
                                name: "Label B",
                                catalogNumbers: ["BBB-002"]
                            )
                        ],
                        pick: BridgePressingLink(
                            record: BridgeLookupRef(
                                catalog: .musicBrainz,
                                key: "rel-bar-1"
                            ),
                            partners: []
                        ),
                        agreements: BridgeAgreements(
                            discId: false,
                            barcode: true,
                            catalog: false,
                            label: false,
                            year: false,
                            country: false,
                            notes: nil
                        )
                    )
                ],
                narrowedOut: [],
                offersRows: true,
                discogsPage: nil,
                discogsPageWithNarrowedOut: nil
            )
        ],
        offersRows: true
    )

    /// Settled OCR/text signals — catalogs plus cover free-text.
    public static let settledSignals = Signals(
        bridge: BridgeSignals(
            text: .settled(
                catalogs: ["WPCR-80001"],
                freeText: [
                    "Artist Name",
                    "Album Title",
                    "Label Records JP - WPCR-80001",
                    "Recorded at Studio A",
                    "Produced by Producer Name",
                ]
            )
        )
    )

    /// Catalog numbers extraction found and nobody has activated.
    static let catalogCandidates: [BridgeCatalogCandidate] = [
        BridgeCatalogCandidate(value: "LC 6006"),
        BridgeCatalogCandidate(value: "BN-4055"),
        BridgeCatalogCandidate(value: "7243 8 29100"),
        BridgeCatalogCandidate(value: "CDP 546"),
    ]

    // MARK: - Typed-search runs

    /// The one line of a search that still waits on Discogs.
    static let searchSources = [
        BridgeSourceSearchEntry(source: .discogs, state: .searching)
    ]

    /// A settled search over both providers, with results.
    public static let manualSearchRun = TypedSearch(
        head: BridgeTypedSearchHead(
            query: .general(artist: "Artist Name", album: "Album Title One"),
            unusableBarcode: nil,
            status: .found
        ),
        sources: [],
        groups: searchGroupsManualBridge
    )

    /// MusicBrainz has landed; Discogs is still out.
    public static let searchRunInFlight = TypedSearch(
        head: BridgeTypedSearchHead(
            query: .general(artist: "Artist Name", album: "Album Title One"),
            unusableBarcode: nil,
            status: .searching
        ),
        sources: searchSources,
        groups: searchGroupsManualBridge
    )

    // MARK: - Pane states

    /// Find online before an automatic run starts.
    public static let searchStateIdle = searchState(identifyState: .idle)

    public static let searchStateTriangulating = searchState(
        identifyState: .triangulating(
            run: identifyRunInFlight,
            narrowedOutCount: 0
        ),
        groups: [searchGroupExact],
        signals: settledSignals
    )

    /// The terminal Found verdict: one album, both sources cross-linked.
    public static let searchStateFoundExact = searchState(
        identifyState: .found(
            run: identifyRunFound,
            trackCount: 11,
            narrowedOutCount: 0,
            folderCheck: nil,
            offersSharedAlbum: false,
            coverFailure: nil
        ),
        groups: [searchGroupExact],
        signals: settledSignals
    )

    /// `group` with every row set aside.
    static func setAside(_ group: BridgeReleaseGroup) -> BridgeReleaseGroup {
        var group = group
        group.sections = group.sections.map { section in
            BridgePressingSection(
                album: section.album,
                pressings: [],
                narrowedOut: section.pressings + section.narrowedOut,
                offersRows: false,
                discogsPage: nil,
                discogsPageWithNarrowedOut: section.discogsPageWithNarrowedOut
            )
        }
        group.offersRows = false
        return group
    }

    /// The exact album with its earlier pressing set aside.
    static let searchGroupExactWithSetAside: ReleaseGroup = {
        var group = searchGroupExactBridge
        group.sections = [
            BridgePressingSection(
                album: nil,
                pressings: [exactPressings[1]],
                narrowedOut: [exactPressings[0]],
                offersRows: true,
                discogsPage: discogsPageOfAlbum6,
                discogsPageWithNarrowedOut: discogsPageOfAlbum6
            )
        ]
        return ReleaseGroup(
            bridge: group,
            reportingTo: BugReports(RecordingBugReporter())
        )
    }()

    /// One release agreed on, with other pressings and albums set aside.
    static let searchStateNarrowedOut = searchState(
        identifyState: .found(
            run: identifyRunFound,
            trackCount: 11,
            narrowedOutCount: 3,
            folderCheck: nil,
            offersSharedAlbum: false,
            coverFailure: nil
        ),
        groups: [searchGroupExactWithSetAside]
            + [discidOnlyGroup, barcodeOnlyGroup]
            .map(setAside)
            .map {
                ReleaseGroup(
                    bridge: $0,
                    reportingTo: BugReports(RecordingBugReporter())
                )
            },
        signals: settledSignals
    )

    /// The Disc ID and the barcode named different albums, all offered.
    public static let bridgeDisagreementState = BridgeIdentifyState.found(
        run: identifyRunFound,
        trackCount: 11,
        narrowedOutCount: 0,
        folderCheck: nil,
        offersSharedAlbum: false,
        coverFailure: nil
    )

    /// Both signals ran and neither source knew them.
    public static let searchStateNotFound = searchState(
        identifyState: .notFoundAnywhere(run: identifyRunNothingFound),
        signals: settledSignals
    )

    /// Both signals ran, neither source knew them, and the folder waits on
    /// the person.
    static let searchStateNotFoundNeedsYou = searchState(
        identifyState: .notFoundAnywhere(run: identifyRunNothingFound),
        signals: settledSignals,
        needsYou: .notFound
    )

    /// The folder carries nothing to look up and nothing to offer.
    public static let searchStateNoSignals = searchState(
        identifyState: .manualOnly(trackCount: 9, run: nil),
        signals: settledSignals
    )

    /// Nothing to look up on its own, but catalog numbers to activate.
    public static let searchStateAwaitingCatalog = searchState(
        identifyState: .manualOnly(
            trackCount: 9,
            run: identifyRunAwaitingCatalog
        ),
        signals: settledSignals
    )

    /// One source dropped while the other's matches stand.
    static let searchStateSourceFailure = searchState(
        identifyState: .failed(
            run: identifyRunProviderFailed,
            // The band's cell shows the failure.
            failureLines: nil,
            narrowedOutCount: 0,
            offersSharedAlbum: false
        ),
        groups: [searchGroupExact]
    )

    /// Nothing answered, and the band's failed cells say why.
    static let searchStateAllSourcesFailed = searchState(
        identifyState: .failed(
            run: BridgeIdentifyRun(
                providers: [.musicBrainz, .discogs],
                discId: .read(discs: [
                    BridgeDiscIdRow(
                        discId: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-",
                        lookup: .failed(failure: .network),
                        chip: .init(
                            look: .on,
                            trailing: .failed(failure: .network)
                        )
                    )
                ]),
                barcode: .rows(
                    rows: [
                        BridgeSignalValueRow(
                            value: "0123456789012",
                            excluded: false,
                            chip: .init(
                                look: .on,
                                trailing: .failed(
                                    failure: .provider(status: 503)
                                )
                            )
                        )
                    ]
                ),
                catalog: .noneFound,
                isrc: .absent,
                search: .notNeeded,
                foundKinds: [],
                readingArtwork: false,
                artworkImage: nil
            ),
            // The band's cells show both failures.
            failureLines: nil,
            narrowedOutCount: 0,
            offersSharedAlbum: false
        )
    )

    /// A sole match picked automatically and being read, its row
    /// spinning.
    static let searchStateReadingPick = searchState(
        identifyState: .found(
            run: identifyRunFound,
            trackCount: 11,
            narrowedOutCount: 0,
            folderCheck: nil,
            offersSharedAlbum: false,
            coverFailure: nil
        ),
        groups: [
            ReleaseGroup(
                bridge: BridgeReleaseGroup(
                    id: "group-preview",
                    titles: ["Album Title"],
                    artists: [.named("Artist Name")],
                    coverArt: nil,
                    sources: searchGroupExactBridge.sources,
                    sections: [
                        BridgePressingSection(
                            album: nil,
                            pressings: [pressingBeingRead],
                            narrowedOut: [],
                            offersRows: true,
                            discogsPage: discogsPageOfAlbum6,
                            discogsPageWithNarrowedOut: discogsPageOfAlbum6
                        )
                    ],
                    offersRows: true
                ),
                reportingTo: BugReports(RecordingBugReporter())
            )
        ],
        signals: settledSignals
    )

    /// The later exact pressing as identification's own pick, while core
    /// reads it.
    static let pressingBeingRead: BridgePressing = {
        var pressing = exactPressings[1]
        pressing.chosen = true
        pressing.pickBeingRead = true
        return pressing
    }()

    /// A sole match whose release lists no tracks: offered, not picked,
    /// with the check it failed under its row.
    static let searchStateSoleUnchecked = searchState(
        identifyState: .found(
            run: identifyRunFound,
            trackCount: 13,
            narrowedOutCount: 0,
            folderCheck: .sourceTracksUnknown,
            offersSharedAlbum: false,
            coverFailure: nil
        ),
        groups: [
            ReleaseGroup(
                bridge: BridgeReleaseGroup(
                    id: "group-preview",
                    titles: ["Album Title"],
                    artists: [.named("Artist Name")],
                    coverArt: nil,
                    sources: searchGroupExactBridge.sources,
                    sections: [
                        BridgePressingSection(
                            album: nil,
                            pressings: [exactPressings[1]],
                            narrowedOut: [],
                            offersRows: true,
                            discogsPage: discogsPageOfAlbum6,
                            discogsPageWithNarrowedOut: discogsPageOfAlbum6
                        )
                    ],
                    offersRows: true
                ),
                reportingTo: BugReports(RecordingBugReporter())
            )
        ],
        signals: settledSignals
    )

    /// The pane's state with everything but the given parts left default.
    public static func searchState(
        identifyState: IdentifyState?,
        groups: [ReleaseGroup] = [],
        search: TypedSearch? = nil,
        signals: Signals? = nil,
        artworkImage: BridgeArtworkImageNumber? = nil,
        loadingPick: LoadingPick? = nil,
        needsYou: BridgeNeedsYouReason? = nil,
        musicBrainzBusy: Bool = false,
        error: DisplayError? = nil,
        runFailure: DisplayError? = nil,
        matchesFailure: DisplayError? = nil,
        searchFailure: DisplayError? = nil,
    ) -> ImportSearchState {
        ImportSearchState(
            identification: LibraryProjectionState(
                value: identifyState.map {
                    Identification(
                        state: $0,
                        hasGroups: !groups.isEmpty,
                        musicBrainzBusy: musicBrainzBusy
                    )
                },
                delivered: identifyState != nil,
                error: runFailure
            ),
            matches: LibraryProjectionState(
                value: groups,
                delivered: true,
                error: matchesFailure
            ),
            error: error,
            search: LibraryProjectionState(
                value: search,
                delivered: true,
                error: searchFailure
            ),
            loadingPick: loadingPick,
            isImporting: false,
            isActionable: true,
            signals: signals,
            artworkImage: artworkImage,
            needsYou: needsYou,
        )
    }
}
