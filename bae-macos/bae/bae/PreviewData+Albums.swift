#if DEBUG
    import BaeKit
    import Foundation

    extension PreviewData {
        // MARK: - Album Details

        private static func makeTracks(
            _ names: [String],
            artist: String,
            side: UInt32 = 1,
            positionText: (Int) -> String = {
                String($0 + 1)
            },
        ) -> [BridgeTrack] {
            names.enumerated()
                .map { index, name in
                    let durationMs = UInt64((170 + (index * 37) % 170) * 1000)
                    return BridgeTrack(
                        id: "t-d\(side)-\(index + 1)",
                        title: name,
                        durationMs: durationMs,
                        durationClock: BridgeDurationClock.length(
                            ms: durationMs
                        ),
                        artistLine: .named(artist),
                        displayArtist: nil,
                        positionText: positionText(index),
                        works: [],
                        rating: .stars(mine: nil),
                    )
                }
        }

        /// The group's runtime in whole minutes, rounded half up as core does.
        private static func groupDuration(_ tracks: [BridgeTrack])
            -> BridgeDurationUnits?
        {
            let ms = tracks.reduce(UInt64(0)) { $0 + $1.durationMs }
            guard ms > 0 else { return nil }
            let minutes = (ms + 30_000) / 60_000
            return minutes >= 60
                ? .hoursAndMinutes(hours: minutes / 60, minutes: minutes % 60)
                : .minutesOnly(minutes: minutes)
        }

        /// A two-part release's tracks plus the matching per-side groups, so the
        /// shot renders real "Side A" / "Disc 2" headers.
        private static func twoSide(
            artist: String,
            isVinyl: Bool,
            disc1: [String],
            disc2: [String],
        ) -> (tracks: [BridgeTrack], groups: [BridgeTrackGroup]) {
            func side(
                _ sideNumber: UInt32,
                letter: String,
                names: [String],
            ) -> (tracks: [BridgeTrack], group: BridgeTrackGroup) {
                let tracks = makeTracks(names, artist: artist, side: sideNumber)
                {
                    index in
                    isVinyl ? "\(letter)\(index + 1)" : "\(index + 1)"
                }
                let groupSide: BridgeTrackSide =
                    isVinyl
                    ? .sided(sideLetter: letter) : .disc(disc: sideNumber)
                return (
                    tracks,
                    BridgeTrackGroup(
                        side: groupSide,
                        tracks: tracks,
                        totalDuration: groupDuration(tracks),
                        showsTime: true,
                        secondColumnStart: secondColumnStart(tracks)
                    )
                )
            }
            let (tracks1, group1) = side(1, letter: "A", names: disc1)
            let (tracks2, group2) = side(2, letter: "B", names: disc2)
            return (tracks1 + tracks2, [group1, group2])
        }

        private struct AlbumFixture {
            let id: String
            let title: String
            let artist: String
            let year: Int32
        }

        private struct ReleaseIdentifiers {
            /// Each label with its own catalog numbers, as the edition line prints them.
            let labels: [BridgeEditionLabel]
            let area: BridgeReleaseArea
        }

        private enum ReleaseTrackLayout {
            case flat([String])
            case twoPart(first: [String], second: [String])
        }

        private struct ReleaseFixture {
            let name: String?
            let year: Int32?
            let media: [BridgeMediaCount]
            let tracks: ReleaseTrackLayout
            let identifiers: ReleaseIdentifiers?

            init(
                media: [BridgeMediaCount],
                tracks: ReleaseTrackLayout,
                name: String? = nil,
                year: Int32? = nil,
                identifiers: ReleaseIdentifiers? = nil,
            ) {
                self.name = name
                self.year = year
                self.media = media
                self.tracks = tracks
                self.identifiers = identifiers
            }
        }

        /// The fixture's tracks, and the sides or discs they are grouped by.
        private static func makeTrackLayout(
            album: AlbumFixture,
            fixture: ReleaseFixture,
        ) -> (tracks: [BridgeTrack], groups: [BridgeTrackGroup]) {
            switch fixture.tracks {
            case .flat(let names):
                let tracks = makeTracks(names, artist: album.artist)
                return (
                    tracks,
                    [
                        BridgeTrackGroup(
                            side: .flat,
                            tracks: tracks,
                            totalDuration: groupDuration(tracks),
                            showsTime: false,
                            secondColumnStart: secondColumnStart(tracks)
                        )
                    ]
                )
            case .twoPart(let first, let second):
                return twoSide(
                    artist: album.artist,
                    isVinyl: fixture.media.contains {
                        $0.medium == .vinyl || $0.medium == .cassette
                    },
                    disc1: first,
                    disc2: second,
                )
            }
        }

        private static func makeRelease(
            album: AlbumFixture,
            id: String,
            fixture: ReleaseFixture,
        ) -> (release: BridgeRelease, groups: [BridgeTrackGroup]) {
            let (tracks, groups) = makeTrackLayout(
                album: album,
                fixture: fixture
            )
            let year = fixture.year ?? album.year
            let facts = BridgePressingFacts(
                area: fixture.identifiers?.area,
                media: fixture.media,
                status: nil,
                packaging: nil,
                discogsDetails: []
            )
            let release = BridgeRelease(
                id: id,
                albumId: album.id,
                name: fixture.name.map { .named(name: $0) }
                    ?? .described(
                        year: year,
                        media: bridgeMediaTerms(media: fixture.media)
                    ),
                editionTerms: bridgeEditionTerms(
                    year: fixture.year.flatMap {
                        $0 == album.year ? nil : .year(year: $0)
                    },
                    labels: fixture.identifiers?.labels ?? [],
                    area: facts.area
                ),
                facts: facts,
                mediaTerms: bridgeMediaTerms(media: facts.media),
                pressingDetails: bridgePressingDetails(facts: facts),
                storageState: .onOneDevice,
                storageActions: [],
                upload: nil,
                transitioning: false,
                credits: [],
                sourceAudio: nil,
                otherFiles: [],
                hasOtherFiles: false,
                imageFiles: [],
                galleryItems: [],
                galleryItemCount: 0,
                playability: .playable,
                offersPlayback: true,
                showsTransferLines: false,
                moveToThisDevice: nil,
                downloadStatus: nil,
                // Every catalog on the first album's first pressing, so the
                // expansion shot shows what a release a MusicBrainz pick
                // linked all the way out reads like; the rest are the ordinary
                // case of a library nobody has identified.
                records: album.id == "a-01" ? releaseRecordsEveryCatalog : [],
                hasRecords: album.id == "a-01",
                totalDuration: groupDuration(tracks),
                fileCount: 0,
                totalSize: 0,
                cover: nil,
            )
            return (release, groups)
        }

        /// Where core starts a group's second column: after half its tracks,
        /// rounded up, when it has more than eight.
        static func secondColumnStart(_ tracks: [BridgeTrack]) -> UInt32? {
            tracks.count > 8 ? UInt32((tracks.count + 1) / 2) : nil
        }

        private static func makeDetail(
            album: AlbumFixture,
            primary: ReleaseFixture,
            additional: [ReleaseFixture] = [],
        ) -> PreviewAlbum {
            let fixtures = [primary] + additional
            let releaseIds = fixtures.indices.map { index in
                fixtures.count == 1
                    ? "rel-\(album.id)" : "rel-\(album.id)-\(index)"
            }
            let made = zip(releaseIds, fixtures)
                .map { id, fixture in
                    makeRelease(album: album, id: id, fixture: fixture)
                }
            return PreviewAlbum(
                album: BridgeAlbum(
                    id: album.id,
                    title: album.title,
                    year: album.year,
                    isCompilation: false,
                    artistLine: .linked(
                        album.artist,
                        personId: "artist-\(album.id)"
                    ),
                    releaseIds: releaseIds,
                    primaryReleaseId: releaseIds[0],
                    cover: nil,
                ),
                releases: made.map(\.release),
                releaseTrackGroups: made.map(\.groups),
                rating: .stars(mine: nil, raters: nil)
            )
        }

        // periphery:ignore - called by baeShots
        /// The album the boards open in the library window: by default "Low
        /// Tide Hours" by Mara Quill, one CD of ten tracks under no disc
        /// heading, as the boards list them with their lengths. The release
        /// editor's boards open "Northbound" instead, by passing its title,
        /// year, catalog number and tracks (a title and seconds each).
        static func boardAlbumDetail(
            title: String = "Low Tide Hours",
            year: Int32 = 1992,
            catalogNumber: String = "HR-1042",
            tracks: [(String, UInt64)] = [
                ("Harbor Lights", 272), ("The Long Way Home", 312),
                ("Second Floor", 225), ("Low Tide Hours", 303),
                ("Tin Roof", 341), ("Margins", 295),
                ("Weather Report Card", 276), ("Old Dog", 177),
                ("Night Ferry", 276), ("Slow Morning", 622),
            ]
        ) -> PreviewAlbum {
            var detail = makeDetail(
                album: AlbumFixture(
                    id: "board-0",
                    title: title,
                    artist: "Mara Quill",
                    year: year
                ),
                primary: ReleaseFixture(
                    media: [BridgeMediaCount(medium: .cd, count: 1)],
                    tracks: .flat(tracks.map(\.0)),
                    identifiers: ReleaseIdentifiers(
                        labels: [
                            BridgeEditionLabel(
                                name: "Harbor Records",
                                catalogNumbers: [catalogNumber]
                            )
                        ],
                        area: .country(code: "US")
                    )
                )
            )
            let timed = zip(detail.tracks, tracks)
                .map { track, entry in
                    var track = track
                    track.durationMs = entry.1 * 1000
                    track.durationClock = BridgeDurationClock.length(
                        ms: entry.1 * 1000
                    )
                    return track
                }
            detail.trackGroups = [
                BridgeTrackGroup(
                    side: .flat,
                    tracks: timed,
                    totalDuration: groupDuration(timed),
                    showsTime: false,
                    secondColumnStart: secondColumnStart(timed)
                )
            ]
            detail.shownRelease.totalDuration = groupDuration(timed)
            detail.shownRelease.sourceAudio = boardSourceAudio
            return detail
        }

        /// The audio the board's album reads: "FLAC · 44.1 kHz · 16-bit ·
        /// Stereo".
        static let boardSourceAudio = BridgeSourceAudioSummary.uniform(
            descriptor: BridgeSourceAudioDescriptor(
                layout: .file,
                format: BridgeAudioFormat(
                    codec: "FLAC",
                    sampleRateHz: 44_100,
                    bitsPerSample: 16,
                    bitrateKbps: nil,
                    channels: 2
                )
            )
        )

        private static func makeDetail(
            album: AlbumFixture,
            tracks: [String],
            media: [BridgeMediaCount],
        ) -> PreviewAlbum {
            makeDetail(
                album: album,
                primary: ReleaseFixture(
                    media: media,
                    tracks: .flat(tracks),
                ),
            )
        }

        private static func makeDetailTwoPart(
            album: AlbumFixture,
            first: [String],
            second: [String],
            media: [BridgeMediaCount],
        ) -> PreviewAlbum {
            makeDetail(
                album: album,
                primary: ReleaseFixture(
                    media: media,
                    tracks: .twoPart(first: first, second: second),
                    identifiers: ReleaseIdentifiers(
                        labels: [
                            BridgeEditionLabel(
                                name: "Label A",
                                catalogNumbers: ["AB 100"]
                            ),
                            BridgeEditionLabel(
                                name: "Label B",
                                catalogNumbers: ["AB 100"]
                            ),
                            BridgeEditionLabel(
                                name: "Label C",
                                catalogNumbers: ["CL 719"]
                            ),
                        ],
                        area: .country(code: "US"),
                    ),
                ),
            )
        }

        /// The ordered album payloads (a-01..a-23). The single source of truth:
        /// `albums` is `albumDetailList.map(\.album)` and `albumDetails` is keyed by
        /// `album.id`, so the grid summaries and the seeded `releaseDetails` always
        /// agree on release ids.
        static let albumDetailList: [PreviewAlbum] = [
            makeDetail(
                album: .init(
                    id: "a-01",
                    title: "Neon Frequencies",
                    artist: "The Midnight Signal",
                    year: 2023,
                ),
                tracks: [
                    "Broadcast", "Static Dreams", "Frequency Drift",
                    "Night Transmission",
                    "Signal Lost", "Airwave", "Carrier Wave", "Sign Off",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-02",
                    title: "Pacific Standard",
                    artist: "Glass Harbor",
                    year: 2019,
                ),
                tracks: [
                    "Coastal", "Tide Pool", "Harbor Lights", "Salt Air",
                    "Driftwood", "Fog Horn",
                    "Pier 17", "Last Ferry",
                ],
                media: [BridgeMediaCount(medium: .vinyl, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-03",
                    title: "Proof by Induction",
                    artist: "Velvet Mathematics",
                    year: 2021,
                ),
                tracks: [
                    "Axiom", "Recursive", "Limit Theorem", "Derivative",
                    "Integral", "Convergence",
                    "QED",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-04",
                    title: "Seconds",
                    artist: "The Borrowed Time",
                    year: 1974,
                ),
                primary: .init(
                    media: [BridgeMediaCount(medium: .vinyl, count: 1)],
                    tracks: .flat(
                        [
                            "Tick", "Borrowed", "Overdue", "Extension",
                            "Final Notice",
                            "Grace Period",
                        ]
                    ),

                    year: 1974,
                ),
                additional: [
                    .init(
                        media: [BridgeMediaCount(medium: .cd, count: 2)],
                        tracks: .twoPart(
                            first: [
                                "Tick", "Borrowed", "Overdue", "Extension",
                                "Final Notice",
                                "Grace Period",
                            ],
                            second: [
                                "Overtime", "Second Chance", "Borrowed (Demo)",
                                "Final Notice (Live)",
                            ],
                        ),
                        name: "1996 Reissue",
                        year: 1996,
                    )
                ]
            ),
            makeDetail(
                album: .init(
                    id: "a-05",
                    title: "Window Sill",
                    artist: "Apartment Garden",
                    year: 2020,
                ),
                tracks: [
                    "Basil", "Morning Light", "Terracotta", "Propagation",
                    "Root Bound",
                    "Water Day", "New Growth",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-06",
                    title: "Fuel Weight",
                    artist: "The Cold Equations",
                    year: 2018,
                ),
                tracks: [
                    "Launch Window", "Trajectory", "Orbital Decay", "Reentry",
                    "Terminal Velocity",
                    "Escape", "Gravity Well",
                ],
                media: [BridgeMediaCount(medium: .vinyl, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-07",
                    title: "Tomorrow's Forecast",
                    artist: "Newspaper Weather",
                    year: 2023,
                ),
                tracks: [
                    "Partly Cloudy", "High Pressure", "Cold Front",
                    "Scattered Showers",
                    "Clearing Skies", "Weekend Outlook",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-08",
                    title: "Alphabetical",
                    artist: "The Filing Cabinets",
                    year: 2017,
                ),
                tracks: [
                    "A-D", "E-H", "I-L", "M-P", "Q-T", "U-Z", "Miscellaneous",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-09",
                    title: "Level 4",
                    artist: "Parking Structure",
                    year: 2021,
                ),
                tracks: [
                    "Entrance", "Spiral Up", "Compact Only", "Reserved",
                    "Exit Ticket",
                    "Night Rate",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-10",
                    title: "Dial Tone",
                    artist: "The Last Payphone",
                    year: 2019,
                ),
                tracks: [
                    "Insert Coin", "Area Code", "Long Distance", "Collect Call",
                    "Busy Signal",
                    "Disconnected",
                ],
                media: [BridgeMediaCount(medium: .cassette, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-11",
                    title: "Set Theory",
                    artist: "Velvet Mathematics",
                    year: 2019,
                ),
                tracks: [
                    "Union", "Intersection", "Complement", "Subset",
                    "Empty Set", "Cardinality",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-12",
                    title: "Interest",
                    artist: "The Borrowed Time",
                    year: 2020,
                ),
                tracks: [
                    "Principal", "Compound", "Balloon Payment", "Amortization",
                    "Default",
                    "Refinance",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-13",
                    title: "Grow Light",
                    artist: "Apartment Garden",
                    year: 2022,
                ),
                tracks: [
                    "Spectrum", "Photosynthesis", "Chlorophyll", "Dormancy",
                    "Spring Bloom",
                    "Perennial",
                ],
                media: [BridgeMediaCount(medium: .vinyl, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-14",
                    title: "Landlocked",
                    artist: "Glass Harbor",
                    year: 2022,
                ),
                tracks: [
                    "Dry Dock", "Anchor", "Barnacles", "Rust", "Restoration",
                    "Launch Day",
                    "Open Water",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-15",
                    title: "Express",
                    artist: "The Checkout Lane",
                    year: 2023,
                ),
                tracks: [
                    "15 Items", "Price Check", "Coupon", "Self Scan",
                    "Bagging Area", "Receipt",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-16",
                    title: "Floors 1-12",
                    artist: "Stairwell Echo",
                    year: 2018,
                ),
                tracks: [
                    "Lobby", "Ascent", "Landing", "Fire Door", "Roof Access",
                ],
                media: [BridgeMediaCount(medium: .vinyl, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-17",
                    title: "Your Number",
                    artist: "The Waiting Room",
                    year: 2021,
                ),
                tracks: [
                    "Take a Ticket", "Now Serving", "Please Wait",
                    "Next Window", "Closed",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-18",
                    title: "Back Page",
                    artist: "Newspaper Weather",
                    year: 2021,
                ),
                tracks: [
                    "Classifieds", "Obituaries", "Comics", "Crossword",
                    "Horoscope", "Editorial",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-19",
                    title: "Mission Control",
                    artist: "The Cold Equations",
                    year: 2021,
                ),
                tracks: [
                    "Countdown", "Ignition", "Max Q", "MECO", "Orbit Achieved",
                    "Houston",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
            makeDetail(
                album: .init(
                    id: "a-20",
                    title: "Collated",
                    artist: "Copy Machine",
                    year: 2020,
                ),
                tracks: [
                    "Warm Up", "Paper Jam", "Toner Low", "Duplex", "Staple",
                    "Output Tray",
                ],
                media: [BridgeMediaCount(medium: .digital, count: 1)]
            ),
            makeDetailTwoPart(
                album: .init(
                    id: "a-21",
                    title: "Double Feature",
                    artist: "The Midnight Signal",
                    year: 2024,
                ),
                first: [
                    "Opening Night", "Silver Screen", "Intermission",
                    "Plot Twist",
                    "Closing Credits",
                ],
                second: [
                    "Deleted Scenes", "Alternate Ending", "Director's Cut",
                    "Blooper Reel",
                ],
                media: [BridgeMediaCount(medium: .vinyl, count: 1)]
            ),
            makeDetailTwoPart(
                album: .init(
                    id: "a-22",
                    title: "Collected Works",
                    artist: "The Archivists",
                    year: 2019,
                ),
                first: [
                    "Preface", "Chapter One", "Chapter Two", "Interlude",
                    "Chapter Three",
                    "Epilogue", "Marginalia", "Footnotes", "Glossary",
                    "Bibliography",
                ],
                second: [
                    "Appendix A", "Appendix B", "Index", "Errata", "Colophon",
                    "Addendum",
                    "Corrigenda", "Afterword", "About the Author",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
            // Nine tracks over eight: the first disc splits into two columns,
            // the second is short enough to stay one.
            makeDetailTwoPart(
                album: .init(
                    id: "a-23",
                    title: "Field Notes",
                    artist: "Survey Party",
                    year: 2022,
                ),
                first: [
                    "Transect", "Quadrat", "Baseline", "Waypoint", "Contour",
                    "Datum", "Traverse", "Benchmark", "Cairn",
                ],
                second: [
                    "Levelling", "Plumb Line", "Sight Line", "Chainage",
                    "Offset", "Bearing", "Elevation", "Closure",
                ],
                media: [BridgeMediaCount(medium: .cd, count: 1)]
            ),
        ]
    }

    /// A shot album as its page's four reads return it together: the album,
    /// its releases, each release's tracks by side, and the release the page
    /// shows.
    struct PreviewAlbum {
        var album: BridgeAlbum
        /// The album's releases in album order, the primary release first.
        var releases: [BridgeRelease]
        /// Each release's tracks by side, in the order of `releases`.
        var releaseTrackGroups: [[BridgeTrackGroup]]
        var rating: BridgeAlbumRating
        /// The place in `releases` of the release the page shows.
        var shownReleaseIndex = 0

        init(
            album: BridgeAlbum,
            releases: [BridgeRelease],
            releaseTrackGroups: [[BridgeTrackGroup]],
            rating: BridgeAlbumRating
        ) {
            self.album = album
            self.releases = releases
            self.releaseTrackGroups = releaseTrackGroups
            self.rating = rating
        }

        /// The release the page shows.
        var shownRelease: BridgeRelease {
            get { releases[shownReleaseIndex] }
            set { releases[shownReleaseIndex] = newValue }
        }

        /// The shown release's tracks by side.
        var trackGroups: [BridgeTrackGroup] {
            get { releaseTrackGroups[shownReleaseIndex] }
            set { releaseTrackGroups[shownReleaseIndex] = newValue }
        }

        /// The shown release's tracks in playing order.
        var tracks: [BridgeTrack] {
            trackGroups.flatMap(\.tracks)
        }

        /// Returns this album with the release that core shows when a request
        /// chooses `chosenReleaseId`. Core shows the chosen release if the
        /// album holds it, otherwise the primary release, which a fixture
        /// lists first.
        func showing(chosenReleaseId: String?) -> PreviewAlbum {
            var album = self
            album.shownReleaseIndex =
                releases.firstIndex { $0.id == chosenReleaseId } ?? 0
            return album
        }

        /// What the head read returns.
        var head: BridgeAlbumHead {
            BridgeAlbumHead(album: album, rating: rating)
        }

        /// What the release choices read returns.
        var choices: BridgeAlbumReleaseChoices {
            BridgeAlbumReleaseChoices(
                releases: releases.map {
                    BridgeReleaseChoice(id: $0.id, name: $0.name)
                },
                shownReleaseIndex: UInt32(shownReleaseIndex),
                shownReleaseCanBecomePrimary: shownReleaseIndex > 0,
                showsReleaseChoices: releases.count > 1
            )
        }

        /// What the track list read returns.
        var trackList: BridgeAlbumTrackList {
            BridgeAlbumTrackList(
                trackGroups: trackGroups,
                revealedTrackId: nil
            )
        }

        /// What the four reads return together.
        var page: AlbumPageValue {
            AlbumPageValue(
                head: head,
                choices: choices,
                release: shownRelease,
                trackList: trackList
            )
        }

        /// The page as the Mac page draws it.
        var detail: AlbumDetail {
            AlbumDetail(page: page)
        }
    }

    extension PreviewData {
        /// A release every catalog describes: what a MusicBrainz release with
        /// a full set of url-rels seeds.
        static var releaseRecordsEveryCatalog: [BridgeReleaseRecord] {
            bridgeCatalogs()
                .map { catalog in
                    record(
                        catalog,
                        "key-1"
                    )
                }
        }

        static func record(
            _ catalog: BridgeCatalog,
            _ key: String
        ) -> BridgeReleaseRecord {
            BridgeReleaseRecord(
                catalog: catalog,
                url: PreviewData.web("https://example.test/\(key)")
            )
        }
    }
#endif
