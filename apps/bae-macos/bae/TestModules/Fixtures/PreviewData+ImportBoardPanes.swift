import BaeKit
import Foundation

@testable import MacServices
@testable import ReleaseEditing

/// The folders the import boards open in the pane.
extension PreviewData {
    // MARK: - Northbound

    /// Northbound's folder: four files, two images and a rip log.
    static func northboundFolder(images: NorthboundImages)
        -> BridgeFolderCandidate
    {
        boardFolder(.northbound, files: northboundFiles(images: images))
    }

    /// The files of Northbound's folder.
    static func northboundFiles(images: NorthboundImages)
        -> PreviewFolderFiles
    {
        boardFolderFiles(tracks: northboundTracks, images: images.gallery)
    }

    /// The two files of Northbound's folder that a picked release has no
    /// track for.
    static let northboundLeftOutAudio = BridgeLeftOutAudio(
        fileCount: 2,
        files: ["05 Northbound (demo).flac", "06 Margins (live).flac"]
    )

    /// Northbound's draft over four files, with the same import state as its
    /// row, leaving `leftOutAudio` out of the import.
    @MainActor
    static func northboundDraftCandidate(
        images: NorthboundImages,
        live: BridgeCandidateLiveState,
        leftOutAudio: BridgeLeftOutAudio? = nil
    ) -> ImportPaneFixture {
        paneFixture(
            folder: northboundFolder(images: images),
            files: northboundFiles(images: images),
            metadataProvenance: .externalRelease(
                record: BridgeLookupRef(
                    catalog: .musicBrainz,
                    key: "board-northbound"
                )
            ),
            releaseLink: boardLink("board-northbound"),
            edit: northboundEdit(),
            releaseLines: releaseLines(of: northboundEdit(), minutes: 18),
            mapping: northboundMapping(images: images),
            leftOutAudio: leftOutAudio,
            cover: boardCover(images.cover),
            records: boardRecords("board-northbound"),
            live: live,
            importStatus: live.import.map { .importing(step: $0) },
            takesPicks: live.import == nil,
            albumPeople: boardLibraryArtists(northboundArtist)
        )
    }

    /// Long Weekend's draft, read from a release, over the four files of the
    /// board's sample folder, while its import waits its turn.
    @MainActor
    static func longWeekendQueuedCandidate(cover: BridgeMappingImage)
        -> ImportPaneFixture
    {
        let edit = longWeekendEdit()
        let live = triageLive([], status: .queuedToImport).paneFixtureState
        let files = boardFolderFiles(tracks: northboundTracks, images: [cover])
        return paneFixture(
            folder: boardFolder(.longWeekend, files: files),
            files: files,
            metadataProvenance: .externalRelease(
                record: BridgeLookupRef(
                    catalog: .musicBrainz,
                    key: "board-long-weekend"
                )
            ),
            releaseLink: boardLink("board-long-weekend"),
            edit: edit,
            releaseLines: releaseLines(of: edit, minutes: 18),
            mapping: PreviewMappingTable(
                images: [cover],
                trackSides: boardTrackSides(
                    northboundTracks,
                    edits: longWeekendTrackEdits(),
                    artist: .albumArtist
                ),
                files: carriedBoardFiles.map { .file(file: $0) },
                untitledTrackCount: 0
            ),
            cover: boardCover(cover),
            records: boardRecords("board-long-weekend"),
            live: live,
            importStatus: live.import.map { .importing(step: $0) },
            takesPicks: live.import == nil,
            albumPeople: boardLibraryArtists("The Cold Assassins")
        )
    }

    /// Long Weekend's draft: a CD from Rimfire Records, pressed in the US,
    /// over the sample folder's four tracks.
    private static func longWeekendEdit() -> BridgeRawReleaseEdit {
        boardEdit(
            title: "Long Weekend",
            year: "1976",
            pressing: BridgeRawPressingEdit(
                year: "1976",
                labels: [
                    .alone(name: "Rimfire Records", catalogNumber: "RF-0207")
                ],
                barcodes: [],
                facts: pressingFacts(
                    country: "US",
                    media: media(.cd),
                    status: .official
                )
            )
        )
    }

    /// Long Weekend's draft tracks.
    static func longWeekendTrackEdits() -> [BridgeRawTrackEdit] {
        boardTrackEdits(
            northboundTracks.enumerated()
                .map {
                    BoardTrackRow(
                        id: "long-weekend-\($0.offset)",
                        title: $0.element.title,
                        fileId: $0.element.file
                    )
                }
        )
    }

    /// Northbound after its import: the release this device made and the
    /// images its scan read.
    @MainActor
    static func northboundImportedCandidate(
        images: NorthboundImages
    ) -> ImportPaneFixture {
        let release = boardImported(.northbound)
        return ImportPaneFixture(
            head: BridgeImportCandidateHead(
                candidate: northboundFolder(images: images),
                partCount: 0,
                actionable: true,
                placement: .done,
                live: BridgeCandidateLiveState(actions: [.revealFolder]),
                importStatus: .complete(release: release),
                takesPicks: false,
                stage: .imported(release: release)
            ),
            draft: CandidateDraft(
                images: images.gallery.isEmpty
                    ? nil : BridgeCandidateImages(images: images.gallery)
            )
        )
    }

    /// What the library holds for the imported Northbound, as its editor
    /// opens on it: the form's values, and the draft with each track beside
    /// the file it plays from and the files no track plays.
    public static func northboundRelease(cover: BridgeImageRef)
        -> PreviewReleaseEdit
    {
        let edit = northboundEdit()
        let tracks = northboundTrackEdits()
        let draft = PreviewReleaseParts(
            head: BridgeReleaseEditHead(
                cover: cover,
                sourceAudio: .uniform(
                    descriptor: BridgeSourceAudioDescriptor(
                        layout: .file,
                        format: previewSourceAudioFormat
                    )
                ),
                records: boardRecords("board-northbound"),
                discogsPage: nil
            ),
            images: nil,
            sides: [
                BridgeTrackTableSide(
                    side: .flat,
                    runs: northboundTracks.enumerated()
                        .map { index, track in
                            .track(
                                row: tableRow(
                                    tracks[index],
                                    source: .file(name: track.file),
                                    audition: .libraryTrack,
                                    position: "\(index + 1)",
                                    lengthMs: track.durationMs
                                )
                            )
                        }
                )
            ],
            files: carriedBoardFiles.map { .file(file: $0) },
            album: .named(
                albumId: boardImported(.northbound).albumId,
                line: .titleAndPeople(
                    title: edit.albumTitle,
                    artistLine: .named(northboundArtist)
                )
            ),
            albumPeople: boardLibraryArtists(northboundArtist),
            filesToRead: nil,
            facts: ReleaseFormFacts(
                changed: false,
                invalid: nil,
                pressingOffers: pressingOffers
            )
        )
        return PreviewReleaseEdit(values: edit, tracks: tracks, draft: draft)
    }

    // MARK: - Low Tide Hours

    /// Low Tide Hours' five files.
    public static let lowTideHoursTracks = [
        BoardTrack(
            file: "01 Harbor Lights.flac",
            title: "Harbor Lights",
            seconds: 272
        ),
        BoardTrack(
            file: "02 The Long Way Home.flac",
            title: "The Long Way Home",
            seconds: 312
        ),
        BoardTrack(
            file: "03 Second Floor.flac",
            title: "Second Floor",
            seconds: 225
        ),
        BoardTrack(
            file: "04 Low Tide Hours.flac",
            title: "Low Tide Hours",
            seconds: 303
        ),
        BoardTrack(
            file: "05 Tin Roof.flac",
            title: "Tin Roof",
            seconds: 341
        ),
    ]

    static func lowTideHoursCover() throws -> BridgeMappingImage {
        try boardImage("cover.jpg", art: "Low Tide Hours")
    }

    /// Low Tide Hours' draft, read from MusicBrainz.
    static func lowTideHoursEdit() -> BridgeRawReleaseEdit {
        boardEdit(
            title: "Low Tide Hours",
            year: "1992",
            pressing: BridgeRawPressingEdit(
                year: "1992",
                labels: [
                    .alone(name: "Harbor Records", catalogNumber: "HR-1042")
                ],
                barcodes: [.alone("0 41234 56789 2")],
                facts: pressingFacts(
                    country: "US",
                    media: media(.cd),
                    status: .official
                )
            )
        )
    }

    /// Low Tide Hours' draft tracks.
    static func lowTideHoursTrackEdits() -> [BridgeRawTrackEdit] {
        boardTrackEdits(
            lowTideHoursTracks.enumerated()
                .map {
                    BoardTrackRow(
                        id: "low-tide-\($0.offset)",
                        title: $0.element.title,
                        fileId: $0.element.file
                    )
                }
        )
    }

    /// Where the library holds Low Tide Hours: the one album, which holds
    /// the release itself.
    static let lowTideHoursInLibrary = BridgeLibraryStatus.releaseHeld(
        albums: .one(
            album: BridgeLibraryAlbumMatch(
                albumId: "board-0",
                albumTitle: "Low Tide Hours"
            )
        )
    )

    /// The files no track plays from: the rip log.
    static let lowTideHoursFiles = [
        mappingFile(
            previewFile(name: "rip.log", size: 4_000),
            role: .document
        )
    ]

    /// Low Tide Hours' draft, a release the library already holds: its
    /// pick read from MusicBrainz and Discogs, its artist in the library.
    @MainActor
    static func lowTideHoursCandidate(
        cover: BridgeMappingImage,
        session: CandidatePaneState = CandidatePaneState(),
        inLibrary: Bool = true,
        live: BridgeCandidateLiveState = BridgeCandidateLiveState(
            actions: boardDraftActions
        )
    ) -> ImportPaneFixture {
        let tracks = lowTideHoursTracks
        let edit = lowTideHoursEdit()
        let discogsPage = PreviewData.web(
            "https://www.discogs.com/release/board-low-tide-hours"
        )
        let records =
            boardRecords("board-low-tide-hours") + [
                BridgeReleaseRecord(catalog: .discogs, url: discogsPage)
            ]
        let files = boardFolderFiles(tracks: tracks, images: [cover])
        return paneFixture(
            folder: boardFolder(.lowTideHours, files: files),
            files: files,
            metadataProvenance: .externalRelease(
                record: BridgeLookupRef(
                    catalog: .musicBrainz,
                    key: "board-low-tide-hours"
                )
            ),
            releaseLink: boardLink("board-low-tide-hours"),
            edit: edit,
            mapping: PreviewMappingTable(
                images: [cover],
                trackSides: boardTrackSides(
                    tracks,
                    edits: lowTideHoursTrackEdits(),
                    artist: .albumArtist
                ),
                files: lowTideHoursFiles.map { .file(file: $0) },
                untitledTrackCount: 0
            ),
            cover: boardCover(cover),
            session: session,
            records: records,
            discogsPage: discogsPage,
            live: live,
            libraryStatus: inLibrary ? lowTideHoursInLibrary : nil,
            album: inLibrary
                ? .named(
                    albumId: "board-0",
                    line: .titleAndPeople(
                        title: "Low Tide Hours",
                        artistLine: .named("Mara Quill")
                    )
                ) : .new,
            albumPeople: boardLibraryArtists("Mara Quill")
        )
    }

    // MARK: - untitled 07

    /// untitled 07's three files, none of them tagged.
    static let untitledTracks = [
        BoardTrack(file: "track01.flac", title: "", seconds: 252),
        BoardTrack(file: "track02.flac", title: "", seconds: 238),
        BoardTrack(file: "track03.flac", title: "", seconds: 320),
    ]

    /// untitled 07, from whose files bae read nothing to look it up by: a
    /// blank draft over its three files.
    @MainActor
    static func untitledCandidate() -> ImportPaneFixture {
        let edit = blankDraft()
        let files = boardFolderFiles(
            tracks: untitledTracks,
            images: [],
            log: false
        )
        return paneFixture(
            folder: boardFolder(.untitled07, files: files),
            files: files,
            edit: edit,
            mapping: PreviewMappingTable(
                images: [],
                trackSides: boardTrackSides(
                    untitledTracks,
                    edits: blankDraftTracks(
                        files: untitledTracks.map(\.file)
                    ),
                    artist: .empty
                ),
                files: [],
                untitledTrackCount: UInt32(untitledTracks.count)
            ),
            live: needsYou(.nothingToLookUp).paneFixtureState,
            hasCoverOptions: false
        )
    }

    // MARK: - Field Recordings

    /// The audio the first of Field Recordings' sheets describes.
    static let fieldRecordingsContainer = BridgeMappingContainer(
        fileId: "Field Recordings CD1.flac",
        name: "Field Recordings CD1.flac"
    )

    /// One entry of a sheet: its title and the seconds its slice of the
    /// audio runs. The release lists no tracks, so no entry has a listed
    /// length.
    struct CueEntry {
        let title: String
        let seconds: UInt64
    }

    static let fieldRecordingsEntries = [
        CueEntry(title: "Slow Morning", seconds: 622),
        CueEntry(title: "Weather Report Card", seconds: 276),
        CueEntry(title: "Night Ferry", seconds: 276),
    ]

    /// A CUE sheet of Field Recordings' folder, on disc `number`, asking for
    /// its disc's audio file, bound as `bound` says.
    static func fieldRecordingsSheet(
        _ number: Int,
        bound: BridgeSheetBound
    ) -> BridgeSheetGroup {
        let name = "Field Recordings CD\(number).cue"
        let boundTo: BridgeMappingContainer? =
            if case .describes(let container) = bound {
                container
            }
            else {
                nil
            }
        let reference = BridgeSheetLine(
            fileReference: "Field Recordings CD\(number).flac",
            bound: boundTo,
            choices: .readOnOpen
        )
        return BridgeSheetGroup(
            sheetId: name,
            name: name,
            bound: bound,
            boundAudio: reference.bound == nil
                ? .none : .one(line: reference),
            unboundReferences: reference.bound == nil
                ? .one(line: reference) : .none,
            assigned: .disc(UInt32(number)),
            sideChoices: BridgeSheetSideChoice.discs(2)
        )
    }

    /// The first sheet's entries as mapping rows, each slice starting where
    /// the one before it ends.
    static func fieldRecordingsMappings(
        edits: [BridgeRawTrackEdit]
    ) -> [BridgeTrackTableRow] {
        let container = fieldRecordingsContainer
        var startSample: UInt64 = 0
        return fieldRecordingsEntries.enumerated()
            .map { index, entry in
                let from = startSample
                startSample += entry.seconds * 44_100
                return tableRow(
                    edits[index],
                    source: .sheetSlice(
                        start: BridgeDurationClock.length(
                            ms: from * 1_000 / 44_100
                        )
                    ),
                    audition: .preview(
                        audition: BridgeFileAudition(
                            target: BridgePreviewTarget(
                                path: fakePath(container.name),
                                name: container.name,
                                startSample: from,
                                endSample: startSample
                            ),
                            previewing: false
                        )
                    ),
                    position: "\(index + 1)",
                    lengthMs: entry.seconds * 1_000
                )
            }
    }

    /// Field Recordings' draft: two CDs from Harbor Records, three tracks,
    /// each carved from the first CD's audio by its sheet.
    static func fieldRecordingsEdit() -> BridgeRawReleaseEdit {
        BridgeRawReleaseEdit(
            albumTitle: "Field Recordings",
            albumYear: "1979",
            pressing: BridgeRawPressingEdit(
                year: "1979",
                labels: [
                    .alone(name: "Harbor Records", catalogNumber: "HR-0779")
                ],
                barcodes: [],
                facts: pressingFacts(
                    country: "US",
                    media: media(.cd, 2),
                    status: .official,
                    packaging: .jewelCase
                )
            )
        )
    }

    /// Field Recordings' draft tracks.
    static func fieldRecordingsTrackEdits() -> [BridgeRawTrackEdit] {
        fieldRecordingsEntries.enumerated()
            .map { index, entry in
                BridgeRawTrackEdit(
                    id: "fr-\(index)",
                    title: entry.title,
                    file: .sheetSlice(
                        fileId: fieldRecordingsContainer.fileId,
                        sheetId: "Field Recordings CD1.cue",
                        index: UInt32(index)
                    )
                )
            }
    }

    /// The catalog supplies the cover because the scanned folder has no image files.
    static func fieldRecordingsCatalogCover() throws
        -> BridgeRemoteImageSet
    {
        try catalogCover(named: "Field Recordings")
    }

    /// The cover the catalog serves for the album `name`, a file the scene's
    /// image store reads.
    static func catalogCover(named name: String) throws
        -> BridgeRemoteImageSet
    {
        BridgeRemoteImageSet(
            url: try BoardArtwork.fileURL(named: name).path,
            downscaled: []
        )
    }

    /// Field Recordings: two CD sheets, the first bound to its audio and
    /// carving three tracks, the second waiting for the audio it names. The
    /// release lists no tracks.
    @MainActor
    static func fieldRecordingsCandidate(cover: BridgeCoverImageSource)
        -> ImportPaneFixture
    {
        let sheetOne = fieldRecordingsSheet(
            1,
            bound: .describes(container: fieldRecordingsContainer)
        )
        let sheetTwo = fieldRecordingsSheet(
            2,
            bound: .unresolved(requested: ["Field Recordings CD2.flac"])
        )
        let edit = fieldRecordingsEdit()
        // The folder's audio is the two discs' images, which one format
        // describes.
        var files = boardFolderFiles(tracks: [], images: [], log: false)
        files.sourceAudio = .uniform(
            descriptor: BridgeSourceAudioDescriptor(
                layout: .cue,
                format: previewSourceAudioFormat
            )
        )
        return paneFixture(
            folder: boardFolder(.fieldRecordings, files: files),
            files: files,
            metadataProvenance: .externalRelease(
                record: BridgeLookupRef(
                    catalog: .musicBrainz,
                    key: "board-field-recordings"
                )
            ),
            releaseLink: boardLink("board-field-recordings"),
            edit: edit,
            mapping: PreviewMappingTable(
                images: [],
                trackSides: [
                    BridgeTrackTableSide(
                        side: .flat,
                        runs: [
                            .sheet(
                                sheet: sheetOne,
                                rows: fieldRecordingsMappings(
                                    edits: fieldRecordingsTrackEdits()
                                )
                            ),
                            .sheet(sheet: sheetTwo, rows: []),
                        ]
                    )
                ],
                files: [],
                untitledTrackCount: 0
            ),
            cover: cover,
            placement: .pending(folderCheck: .sourceTracksUnknown),
            records: boardRecords("board-field-recordings"),
            live: BridgeCandidateLiveState(actions: boardDraftActions),
            albumPeople: boardLibraryArtists("Mara Quill")
        )
    }

    // MARK: - Copper Sky and Winter Kitchen

    /// A folder no catalog has: the title and artist its files' tags give,
    /// which the run's title search asked by, and the catalog number its rip
    /// log states.
    struct NotFoundFolder: Sendable {
        let folder: BoardFolder
        let album: String
        let artist: String
        let catalogNumber: String
    }

    static let copperSky = NotFoundFolder(
        folder: .copperSky,
        album: "Copper Sky",
        artist: "Odile Fen",
        catalogNumber: "FR-12"
    )

    static let winterKitchen = NotFoundFolder(
        folder: .winterKitchen,
        album: "Winter Kitchen",
        artist: "Odile Fen",
        catalogNumber: "ODF-7"
    )

    /// The two sides each folder no catalog has holds, titled by their tags.
    static let notFoundTracks = [
        BoardTrack(file: "01 Side A.flac", title: "Side A", seconds: 1_284),
        BoardTrack(file: "02 Side B.flac", title: "Side B", seconds: 1_342),
    ]

    static func notFoundCover(_ found: NotFoundFolder) throws
        -> BridgeMappingImage
    {
        try boardImage("\(found.album).jpg", art: found.album)
    }

    /// `found`'s folder with the draft its files' tags give, on the pane as
    /// the person left it in `session`.
    @MainActor
    static func notFoundCandidate(
        _ found: NotFoundFolder,
        image: BridgeMappingImage,
        session: CandidatePaneState
    ) -> ImportPaneFixture {
        let edit = boardEdit(
            title: found.album,
            year: ""
        )
        let notFoundTrackEdits = boardTrackEdits(
            notFoundTracks.enumerated()
                .map {
                    BoardTrackRow(
                        id: "\(found.folder.path)-\($0.offset)",
                        title: $0.element.title,
                        fileId: $0.element.file
                    )
                }
        )
        let files = boardFolderFiles(tracks: notFoundTracks, images: [image])
        return paneFixture(
            folder: boardFolder(found.folder, files: files),
            files: files,
            metadataProvenance: .fileMetadata,
            edit: edit,
            mapping: PreviewMappingTable(
                images: [image],
                trackSides: boardTrackSides(
                    notFoundTracks,
                    edits: notFoundTrackEdits,
                    artist: .albumArtist
                ),
                files: [],
                untitledTrackCount: 0
            ),
            cover: boardCover(image),
            session: session,
            live: needsYou(.notFound).paneFixtureState,
            albumPeople: boardLibraryArtists(found.artist)
        )
    }

    /// The identify run that found nothing for `found`, asking `providers`:
    /// the folder has no Disc ID and no barcode, and no provider matched its
    /// catalog number or its title.
    static func notFoundRun(
        _ found: NotFoundFolder,
        providers: [BridgeLookupCatalog]
    ) -> BridgeIdentifyRun {
        let nothingFound = BridgeChipState(look: .on, trailing: .nothing)
        return BridgeIdentifyRun(
            providers: providers,
            discId: .absent,
            barcode: .absent,
            catalog: .numbers(
                rows: [
                    BridgeSignalValueRow(
                        value: found.catalogNumber,
                        excluded: false,
                        chip: nothingFound
                    )
                ],
                candidates: []
            ),
            isrc: .absent,
            search: .searched(
                album: found.album,
                artist: found.artist,
                chip: nothingFound
            ),
            foundKinds: [],
            readingArtwork: false,
            artworkImage: nil
        )
    }

    /// What `found`'s pane shows: identification found nothing asking
    /// `providers`, and `search` is the typed search out for it, if any.
    static func notFoundRuntime(
        _ found: NotFoundFolder,
        providers: [BridgeLookupCatalog],
        search: TypedSearch? = nil,
        musicbrainzBusy: Bool = false
    ) -> CandidateIdentifyRead {
        CandidateIdentifyRead.delivered(
            runtime: BridgeCandidateRuntimeSnapshot(
                identifyState: .state(
                    state: .notFoundAnywhere(
                        run: notFoundRun(found, providers: providers)
                    )
                ),
                hasGroups: false,
                musicbrainzBusy: musicbrainzBusy
            ),
            cards: BridgeCandidateCards(groups: []),
            typed: search
        )
    }

    /// One of Copper Sky's pressings on MusicBrainz.
    private static func copperSkyPressing(
        _ year: Int32,
        _ catalog: String,
        _ id: String,
        _ facts: BridgePressingFacts
    ) -> BridgePressing {
        boardMusicBrainzPressing(
            boardMusicBrainzRecord(
                id: id,
                year: year,
                facts: facts,
                groupId: "board-copper-sky"
            ),
            label: "Fen Records",
            catalog: catalog
        )
    }

    /// A release only MusicBrainz lists, of the album group `groupId`.
    static func boardMusicBrainzRecord(
        id: String,
        year: Int32,
        facts: BridgePressingFacts,
        groupId: String
    ) -> BridgeMetadataResult {
        BridgeMetadataResult(
            source: .musicBrainz,
            releaseId: id,
            year: year,
            facts: facts,
            barcodes: [],
            sourceGroupId: groupId
        )
    }

    /// A pressing of `record` alone, with one label and its catalog number.
    static func boardMusicBrainzPressing(
        _ record: BridgeMetadataResult,
        label: String,
        catalog: String,
        inLibrary: Bool = false,
        agreements: BridgeAgreements? = nil
    ) -> BridgePressing {
        BridgePressing(
            releases: [record],
            labels: [
                BridgeEditionLabel(name: label, catalogNumbers: [catalog])
            ],
            pick: BridgePressingLink(
                record: BridgeLookupRef(
                    catalog: .musicBrainz,
                    key: record.releaseId
                ),
                partners: []
            ),
            inLibrary: inLibrary,
            agreements: agreements
        )
    }

    /// Copper Sky's release group, its album in two pressings.
    private static func copperSkyGroup() throws -> BridgeReleaseGroup {
        BridgeReleaseGroup(
            id: "board-copper-sky",
            titles: [copperSky.album],
            artists: [.named(copperSky.artist)],
            // The catalog serves the cover as a file the scene's image store
            // reads, so the card draws it as the board does.
            coverArt: BridgeRemoteCover(
                image: try catalogCover(named: copperSky.album),
                sourceName: "Cover Art Archive",
                label: .lead(releaseGroup: true, pictureType: .front)
            ),
            sources: [
                BridgeReleaseGroupSource(
                    source: .musicBrainz,
                    groupUrl:
                        PreviewData.web(
                            "https://musicbrainz.org/release-group/board-copper-sky"
                        ),
                    albumLinksUnread: false
                )
            ],
            sections: [
                BridgePressingSection(
                    album: nil,
                    pressings: [
                        copperSkyPressing(
                            1972,
                            "FR-12",
                            "board-copper-sky-lp",
                            pressingFacts(country: "GB", media: media(.vinyl))
                        ),
                        copperSkyPressing(
                            1995,
                            "FRCD-12",
                            "board-copper-sky-cd",
                            pressingFacts(
                                media: media(.cd),
                                discogsDetails: [.remastered]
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
        )
    }

    /// Copper Sky's typed search, as the sources answer it: MusicBrainz has
    /// its album in two pressings, and Discogs has not answered.
    static func copperSkySearch() throws -> TypedSearch {
        TypedSearch(
            head: BridgeTypedSearchHead(
                query: .general(
                    artist: copperSky.artist,
                    album: copperSky.album
                ),
                unusableBarcode: nil,
                status: .searching
            ),
            sources: searchSources,
            groups: [try copperSkyGroup()]
        )
    }

    /// Copper Sky's typed search while MusicBrainz has yet to answer it.
    static func copperSkyBusySearch() -> TypedSearch {
        TypedSearch(
            head: BridgeTypedSearchHead(
                query: .general(
                    artist: copperSky.artist,
                    album: copperSky.album
                ),
                unusableBarcode: nil,
                status: .searching
            ),
            sources: [
                BridgeSourceSearchEntry(
                    source: .musicBrainz,
                    state: .searching
                )
            ],
            groups: []
        )
    }

    // MARK: - Skipped

    /// Harbor Waltz as its read answers it: its one image, then its other
    /// files, two of its audio files damaged.
    static func boardHarborWaltzDetail(
        candidate: BridgeInvalidCandidate,
        image: BridgeMappingImage
    ) -> InvalidFolder {
        InvalidFolder(
            head: candidate,
            imageRead: BridgeCandidateImages(images: [image]),
            fileRead: BridgeInvalidCandidateFiles(files: [
                mappingFile(
                    previewFile(
                        name: "01 Harbor Waltz.flac",
                        size: 28_400_000
                    ),
                    role: .audio
                ),
                mappingFile(
                    previewFile(
                        name: "02 Night Shift.flac",
                        size: 0
                    ),
                    role: .damagedAudio(damage: .empty)
                ),
                mappingFile(
                    previewFile(
                        name: "03 Tide Table.flac",
                        size: 31_200_000
                    ),
                    role: .damagedAudio(damage: .unreadable)
                ),
                mappingFile(
                    previewFile(
                        name: "04 Last Ferry.flac",
                        size: 26_900_000
                    ),
                    role: .audio
                ),
                mappingFile(
                    previewFile(
                        name: "notes.txt",
                        size: 2_000
                    ),
                    role: .document
                ),
            ])
        )
    }
}
