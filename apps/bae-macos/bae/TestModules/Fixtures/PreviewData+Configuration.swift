import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

@testable import MacServices
@testable import ReleaseEditing

extension PreviewData {
    // MARK: - Config and edit-metadata fixtures

    /// The choices the Add menus of a shot's pressing offer. The menus are
    /// closed in every shot, so one fixed set stands for each draft's.
    public static let pressingOffers = BridgePressingOffers(
        media: [.cd, .vinyl, .cassette],
        discogsDetails: [.lp, .remastered]
    )

    /// The album artists of the metadata-editor drafts, as the editor's read
    /// answers the field: one library artist and one new artist.
    static let editMetadataAlbumArtists = BridgeArtistField(
        standing: .someNew(count: 1),
        credits: [
            BridgeStandingCredit(
                credited: pickedArtist("Artist Name", personId: "artist-1"),
                standing: .library(image: nil)
            ),
            BridgeStandingCredit(
                credited: artistCredit("New Artist Name"),
                standing: .new(suggested: nil)
            ),
        ]
    )

    /// A raw release edit for metadata-editor shots: the album and
    /// pressing fields.
    static func editMetadataDraft() -> BridgeRawReleaseEdit {
        BridgeRawReleaseEdit(
            albumTitle: "Album Title",
            albumPersonAssignments: editMetadataAlbumArtists.credits.map(
                \.credited
            ),
            albumYear: "1983",
            pressing: BridgeRawPressingEdit(
                year: "1997",
                labels: [
                    BridgeLabelRow(
                        label: BridgeRawLabelEdit(
                            name: "Label A",
                            catalogNumber: "AB 100"
                        ),
                        place: .first,
                        removalName: "Label A"
                    ),
                    BridgeLabelRow(
                        label: BridgeRawLabelEdit(
                            name: "Label B",
                            catalogNumber: "CL 719"
                        ),
                        place: .last,
                        removalName: "Label B"
                    ),
                ],
                barcodes: [.alone("000000000000")],
                facts: PreviewData.pressingFacts(
                    country: "US",
                    media: PreviewData.media(.cd)
                )
            ),
        )
    }

    /// The tracks of the metadata editor's form: `trackCount` of them. Blank
    /// track artists exercise the album-artist inheritance path.
    static func editMetadataTracks(
        trackCount: Int,
        blankTrackArtists: Bool = true
    ) -> [BridgeRawTrackEdit] {
        (1...trackCount)
            .map { n in
                BridgeRawTrackEdit(
                    id: "t-\(n)",
                    title: "Track Title \(n)",
                    personAssignments: blankTrackArtists
                        ? .albumPeople
                        : .explicit(
                            assignments: [
                                artistCredit("Track Artist \(n)")
                            ]
                        ),
                    file: .standalone(fileId: "\(n).flac")
                )
            }
    }

    /// A compilation's worth of album artists as the editor's read answers
    /// the field: ten library artists and two new ones.
    static let manyAlbumArtists = BridgeArtistField(
        standing: .someNew(count: 2),
        credits: (1...10)
            .map { n in
                BridgeStandingCredit(
                    credited: pickedArtist(
                        "Artist Name \(n)",
                        personId: "artist-\(n)"
                    ),
                    standing: .library(image: nil)
                )
            } + [
                BridgeStandingCredit(
                    credited: artistCredit("New Artist One"),
                    standing: .new(suggested: nil)
                ),
                BridgeStandingCredit(
                    credited: artistCredit("New Artist Two"),
                    standing: .new(suggested: nil)
                ),
            ]
    )

    /// A release of `trackCount` tracks as its editor opens on it.
    public static func releaseEdit(trackCount: Int) -> PreviewReleaseEdit {
        let edit = editMetadataDraft()
        let tracks = editMetadataTracks(trackCount: trackCount)
        let format = BridgeAudioFormat(
            codec: "FLAC",
            sampleRateHz: 44_100,
            bitsPerSample: 16,
            bitrateKbps: nil,
            channels: 2
        )
        let draft = PreviewReleaseParts(
            head: BridgeReleaseEditHead(
                cover: nil,
                sourceAudio: .uniform(
                    descriptor: BridgeSourceAudioDescriptor(
                        layout: .file,
                        format: format
                    )
                ),
                records: nil
            ),
            images: nil,
            sides: [
                BridgeTrackTableSide(
                    side: .flat,
                    runs: tracks.enumerated()
                        .map { index, track in
                            .track(
                                row: releaseEditRow(
                                    track,
                                    index: index,
                                    source: .file(
                                        name: "Track \(index + 1).flac"
                                    )
                                )
                            )
                        }
                )
            ],
            files: libraryReleaseFiles.map { .file(file: $0) },
            album: .named(
                albumId: "album-preview",
                line: .titleAndPeople(
                    title: edit.albumTitle,
                    artistLine: .named("Preview Artist")
                )
            ),
            albumPeople: editMetadataAlbumArtists,
            filesToRead: nil,
            facts: ReleaseFormFacts(
                changed: false,
                invalid: nil,
                pressingOffers: pressingOffers
            )
        )
        return PreviewReleaseEdit(values: edit, tracks: tracks, draft: draft)
    }

    /// The release editor's row of the track `track`, the one at `index`,
    /// naming `source`.
    static func releaseEditRow(
        _ track: BridgeRawTrackEdit,
        index: Int,
        source: BridgeTrackSource
    ) -> BridgeTrackTableRow {
        tableRow(
            track,
            source: source,
            audition: .libraryTrack,
            position: String(index + 1),
            lengthMs: UInt64(180_000 + index * 12_000)
        )
    }

    /// The row of the unsaved track that plays the whole file `name` once
    /// its CUE sheet is ignored, made from `track`.
    static func wholeFileRow(
        _ track: BridgeRawTrackEdit,
        fileId: String,
        name: String,
        lengthMs: UInt64
    ) -> BridgeTrackTableRow {
        var whole = track
        whole.id = fileId
        whole.title = (name as NSString).deletingPathExtension
        return tableRow(
            whole,
            source: .file(name: name),
            audition: .unsaved,
            position: "1",
            lengthMs: lengthMs
        )
    }

    /// An editor over a library holding `release`.
    @MainActor
    public static func releaseEditor(
        holding release: PreviewReleaseEdit = releaseEdit(trackCount: 5)
    ) -> ReleaseEditor {
        ReleaseEditor(
            openReleaseEdit: { _ in
                PreviewReleaseLibrary(release: release).opened()
            }
        )
    }

    public static func artistCredit(_ name: String) -> BridgeCredited {
        .typed(name)
    }

    public static func pickedArtist(
        _ name: String,
        personId: String
    ) -> BridgeCredited {
        .picked(
            BridgeExistingPerson(
                personId: personId,
                name: name,
                sortName: nil,
                musicbrainzArtistId: nil,
                discogsArtistId: nil
            )
        )
    }

    /// The library an artist field's search reads in shots.
    static func artistAssignmentsLibrary() -> Library {
        Library(artistSearch: { _ in artistSearch() })
    }

    /// Two library artists of one name for an artist field's search,
    /// whatever is typed; the first found by another name.
    static func artistSearch() -> BridgeListQueries<BridgeArtistSearchResult> {
        .fixed(
            [
                BridgeArtistSearchResult(
                    artist: BridgeExistingPerson(
                        personId: "artist-1",
                        name: "Artist Name",
                        sortName: "Name, Artist",
                        musicbrainzArtistId: nil,
                        discogsArtistId: nil
                    ),
                    image: nil,
                    matchedOtherName: "Artist Alias",
                    says: nil
                ),
                BridgeArtistSearchResult(
                    artist: BridgeExistingPerson(
                        personId: "artist-2",
                        name: "Artist Name",
                        sortName: "Name, Artist",
                        musicbrainzArtistId: nil,
                        discogsArtistId: nil
                    ),
                    image: nil,
                    matchedOtherName: nil,
                    says: nil
                ),
            ],
            answers: UnansweredCount()
        )
    }
}

/// A release as its editor opens on it in previews, shots and tests: the
/// values of the form the editor holds, and the parts beside them.
public struct PreviewReleaseEdit: Sendable {
    public var values: BridgeRawReleaseEdit
    /// The form's tracks, which the editor reads on the track table's sides.
    public var tracks: [BridgeRawTrackEdit]
    public var draft: PreviewReleaseParts
    /// Whether a save deletes a track that has a rating, a play or a
    /// playlist entry, which core refuses unless the person accepted.
    var deletesTrackData = false
    /// The pressing the form answers for each choice of what the pressing is
    /// that a caller scripts.
    var pressingAnswers: [BridgePressingFactEdit: BridgeRawPressingEdit] = [:]
}

/// A release's library as an editor's form commands meet it: opening reads
/// what it holds, and a save becomes that, or never finishes in a library
/// that holds its saves.
public actor PreviewReleaseLibrary {
    /// What the library held before anything was saved to it.
    nonisolated let opening: PreviewReleaseEdit
    /// Whether a save never finishes, so an editor stays on its wait.
    nonisolated let holdsSaves: Bool
    private var saved: PreviewReleaseEdit

    init(release: PreviewReleaseEdit, holdsSaves: Bool = false) {
        opening = release
        self.holdsSaves = holdsSaves
        saved = release
    }

    /// A session opened before anything was saved.
    nonisolated func opened() -> OpenedReleaseEdit {
        opened(PreviewReleaseEditSession(release: opening))
    }

    func open() -> PreviewReleaseEdit {
        saved
    }

    func save(_ release: PreviewReleaseEdit) -> String {
        saved = release
        saved.draft.facts.changed = false
        saved.deletesTrackData = false
        return "album-preview"
    }

    /// Save `session`'s form, then open the session again on what it saved.
    /// Like core, refuse a save that deletes track data the person has not
    /// accepted losing.
    func save(
        _ session: PreviewReleaseEditSession,
        acceptsTrackDataLoss: Bool
    ) async throws -> SavedReleaseEdit {
        if holdsSaves { try await Task.neverAnswers() }
        let release = await session.release
        if release.deletesTrackData, !acceptsTrackDataLoss {
            throw BridgeError.Diagnostic(
                category: .trackDataWouldBeLost,
                detail: "the save deletes track data"
            )
        }
        let albumId = save(release)
        let values = await session.replace(with: open())
        return SavedReleaseEdit(albumId: albumId, values: values)
    }

    nonisolated func commands() -> ReleaseEditCommands {
        ReleaseEditCommands(
            open: { _ in
                self.opened(
                    PreviewReleaseEditSession(release: await self.open())
                )
            },
            albumSearch: { _ in .fixed([]) },
            catalogApply: { nil }
        )
    }

    /// Open `session`, and return it with the reads that send its parts.
    nonisolated func opened(_ session: PreviewReleaseEditSession)
        -> OpenedReleaseEdit
    {
        OpenedReleaseEdit(
            values: session.opening.values,
            facts: session.opening.draft.facts,
            parts: session.parts(),
            form: commands(of: session)
        )
    }

    /// Pick `pick` as the album `session`'s draft files the release under.
    nonisolated func putAlbum(
        _ pick: BridgeAlbumPick,
        in session: PreviewReleaseEditSession
    ) async {
        _ = await session.change {
            $0.draft.album =
                switch pick {
                case .records: .new
                case .new: .pickedNew
                case .album(let albumId):
                    .picked(
                        albumId: albumId,
                        line: .titleAndPeople(
                            title: "Picked album",
                            artistLine: .named("Preview Artist")
                        )
                    )
                }
        }
    }

    /// `release` with its metadata cleared, as core's clear leaves a form.
    private static func clear(_ release: inout PreviewReleaseEdit) {
        release.values.albumTitle = ""
        release.values.albumYear = ""
        release.values.albumPersonAssignments = []
        release.tracks = release.tracks.map {
            var track = $0
            track.title = ""
            track.personAssignments = .albumPeople
            return track
        }
    }

    /// `release` with the pressing it states for `fact`.
    private static func apply(
        _ fact: BridgePressingFactEdit,
        to release: inout PreviewReleaseEdit
    ) {
        guard let pressing = release.pressingAnswers[fact] else {
            preconditionFailure("No pressing is stated for \(fact).")
        }
        release.values.pressing = pressing
    }

    /// `release` linked to no record, as core's Unlink leaves a form.
    private static func unlink(_ release: inout PreviewReleaseEdit) {
        release.draft.head.records = nil
    }

    /// What `session` does with each command.
    nonisolated func commands(
        of session: PreviewReleaseEditSession
    ) -> ReleaseEditFormCommands {
        ReleaseEditFormCommands(
            setField: { field, value in
                await session.change { release in
                    switch field {
                    case .albumTitle: release.values.albumTitle = value
                    case .albumYear: release.values.albumYear = value
                    case .pressingYear: release.values.pressing.year = value
                    }
                }
            },
            setLabels: { labels in
                await session.change {
                    $0.values.pressing.labels = BridgeLabelRow.rows(labels)
                }
            },
            setBarcodes: { barcodes in
                await session.change {
                    $0.values.pressing.barcodes = BridgeBarcodeRow.rows(
                        barcodes
                    )
                }
            },
            setPressingFact: { fact in
                await session.change { Self.apply(fact, to: &$0) }
            },
            setAlbumPeople: { people in
                await session.change {
                    $0.values.albumPersonAssignments = people
                }
            },
            setTrack: { track in
                await session.change { release in
                    release.tracks = release.tracks.map {
                        $0.id == track.id ? track : $0
                    }
                }
            },
            apply: { _, _ in await session.change { _ in } },
            applyFileTags: { await session.change { _ in } },
            clear: { await session.change { Self.clear(&$0) } },
            unlink: { _ = await session.change { Self.unlink(&$0) } },
            setAlbum: { pick in await self.putAlbum(pick, in: session) },
            setSheetPlace: { sheetFileId, place in
                try await self.putSheet(sheetFileId, at: place, in: session)
            },
            setSheetFile: { sheetFileId, fileReference, audioFileId in
                await self.putSheet(
                    sheetFileId,
                    fileReference,
                    onFile: audioFileId,
                    in: session
                )
            },
            facts: { await session.release.draft.facts },
            cancel: { await session.replace(with: await self.open()) },
            save: {
                try await self.save(session, acceptsTrackDataLoss: $0)
            }
        )
    }
}

/// What the preview library cannot draw: it edits the one draft it opened
/// with and lays no release out again.
enum PreviewReleaseError: Error {
    /// A side pick for a sheet the draft's track table does not show, such
    /// as an ignored one.
    case noSheetOnTable(String)
}

extension PreviewReleaseLibrary {
    /// Update the CUE sheet fixture for the place command.
    nonisolated func putSheet(
        _ sheetFileId: String,
        at place: BridgeSheetPlace,
        in session: PreviewReleaseEditSession
    ) async throws {
        switch place {
        case .on(let side):
            try await putSheet(sheetFileId, onSide: side, in: session)
        case .ignored:
            _ = await session.change {
                Self.ignoreSheet(sheetFileId, in: &$0)
            }
        }
    }

    private nonisolated func putSheet(
        _ sheetFileId: String,
        onSide picked: BridgeMediumSide,
        in session: PreviewReleaseEditSession
    ) async throws {
        let onTable = await session.release.draft.sides?
            .contains { side in
                side.runs.contains { run in
                    guard case .sheet(let sheet, _) = run else { return false }
                    return sheet.sheetId == sheetFileId
                }
            }
        guard onTable == true else {
            throw PreviewReleaseError.noSheetOnTable(sheetFileId)
        }
        _ = await session.change { release in
            release.draft.sides = release.draft.sides?
                .map { side in
                    var side = side
                    side.runs = side.runs.map { run in
                        guard
                            case .sheet(var sheet, let rows) = run,
                            sheet.sheetId == sheetFileId,
                            let choice = sheet.sideChoices.first(where: {
                                $0.side == picked
                            })
                        else { return run }
                        sheet.assigned = choice
                        return .sheet(sheet: sheet, rows: rows)
                    }
                    return side
                }
        }
    }

    /// Bind the FILE line of the CUE sheet `sheetFileId` in `session`'s draft
    /// to the audio file `audioFileId`, one of the line's options: the run
    /// names it, the pop-up checks it, and a save reads it first.
    nonisolated func putSheet(
        _ sheetFileId: String,
        _ fileReference: String,
        onFile audioFileId: String?,
        in session: PreviewReleaseEditSession
    ) async {
        guard let audioFileId else {
            _ = await session.change {
                Self.withoutAudio(sheetFileId, fileReference, in: &$0)
            }
            return
        }
        _ = await session.change { release in
            var picked: [String] = []
            release.draft.sides = release.draft.sides?
                .map { side in
                    var side = side
                    side.runs = side.runs.map { run in
                        guard
                            case .sheet(var sheet, let rows) = run,
                            sheet.sheetId == sheetFileId,
                            case .one(var line) = sheet.boundAudio,
                            let option = line.options.first(where: {
                                $0.fileId == audioFileId
                            })
                        else { return run }
                        let file = BridgeMappingContainer(
                            fileId: option.fileId,
                            name: option.name
                        )
                        line.bound = file
                        sheet.boundAudio = .one(reference: line)
                        sheet.bound = .describes(container: file)
                        picked.append(option.name)
                        return .sheet(sheet: sheet, rows: rows)
                    }
                    return side
                }
            release.draft.filesToRead = picked
        }
    }

    /// The CUE fixture with no audio on its one FILE line.
    static func withoutAudio(
        _ sheetFileId: String,
        _ fileReference: String,
        in release: inout PreviewReleaseEdit
    ) {
        replaceTracks(of: sheetFileId, in: &release) { sheet in
            guard
                case .one(var line) = sheet.boundAudio,
                line.fileReference == fileReference
            else { return false }
            line.bound = nil
            sheet.bound = .unresolved(requested: [fileReference])
            sheet.boundAudio = .none
            sheet.unboundReferences = .one(reference: line)
            return true
        }
    }

    /// The CUE fixture with the sheet ignored.
    static func ignoreSheet(
        _ sheetFileId: String,
        in release: inout PreviewReleaseEdit
    ) {
        replaceTracks(of: sheetFileId, in: &release) { sheet in
            sheet.assigned = nil
            return true
        }
    }

    private static func replaceTracks(
        of sheetFileId: String,
        in release: inout PreviewReleaseEdit,
        caption: (inout BridgeSheetGroup) -> Bool
    ) {
        guard
            let side = release.draft.sides?.first,
            case .sheet(var sheet, _)? = side.runs.first(where: {
                if case .sheet(let sheet, _) = $0 {
                    return sheet.sheetId == sheetFileId
                }
                return false
            }),
            case .describes(let played) = sheet.bound,
            caption(&sheet)
        else { return }
        let length = PreviewData.northboundTracks.reduce(0) {
            $0 + $1.durationMs
        }
        release.draft.sides = [
            BridgeTrackTableSide(
                side: side.side,
                runs: [
                    .track(
                        row: PreviewData.wholeFileRow(
                            release.tracks[0],
                            fileId: played.fileId,
                            name: played.name,
                            lengthMs: length
                        )
                    )
                ]
            )
        ]
        release.draft.files =
            [.sheet(sheet: sheet)] + (release.draft.files ?? [])
        release.deletesTrackData = true
    }
}

/// One session's form and parts in a shot library, which each change edits,
/// and the parts its reads send: each part at once, then each part after
/// each change.
actor PreviewReleaseEditSession {
    /// The form and parts the session opened on.
    nonisolated let opening: PreviewReleaseEdit
    private(set) var release: PreviewReleaseEdit
    private nonisolated let feeds: PreviewReleasePartFeeds

    init(release: PreviewReleaseEdit) {
        opening = release
        self.release = release
        feeds = PreviewReleasePartFeeds(release.draft)
    }

    /// Make `edit` to the form or its parts; returns the form's values.
    func change(_ edit: @Sendable (inout PreviewReleaseEdit) -> Void) async
        -> BridgeRawReleaseEdit
    {
        edit(&release)
        release.draft.facts.changed = true
        await feeds.send(release.draft)
        return release.values
    }

    /// Open the session again on `release`; returns the form's values.
    func replace(with release: PreviewReleaseEdit) async
        -> BridgeRawReleaseEdit
    {
        self.release = release
        await feeds.send(release.draft)
        return release.values
    }

    /// The reads of the session's parts.
    nonisolated func parts() -> ReleaseEditPartReads {
        feeds.reads()
    }
}

extension PreviewData {
    /// A new shot ConfigStore for each shot scene.
    @MainActor
    public static func configStore(
        storage: BridgeStorageLocation? = nil
    ) -> ConfigStore {
        makeConfigStore(libraryFullWidth: false, storage: storage)
    }

    /// Every metadata source and whether the library asks it, in core's
    /// order. The ordinary library asks both; a shot that is about one
    /// source being off or unreachable names that source's state.
    ///
    /// `canChange` is derived the way core derives it, so a fixture cannot
    /// show a switch as movable that core would refuse to move.
    public static func lookupCatalogs(
        musicBrainz: BridgeSourceAvailability = .on,
        discogs: BridgeSourceAvailability = .on
    ) -> [BridgeLookupCatalogSetting] {
        let asked = [musicBrainz, discogs].filter { $0 == .on }
        let onlyAsked = asked.count == 1
        func setting(
            _ catalog: BridgeLookupCatalog,
            _ availability: BridgeSourceAvailability
        ) -> BridgeLookupCatalogSetting {
            BridgeLookupCatalogSetting(
                catalog: catalog,
                availability: availability,
                canChange: !(availability == .on && onlyAsked)
            )
        }
        return [
            setting(.musicBrainz, musicBrainz),
            setting(.discogs, discogs),
        ]
    }

    /// A shot ConfigStore with the given library-width, album-head detail,
    /// side-pause,
    /// casting, MCP server, identification, and Discogs settings — the
    /// shots that vary them build their own;
    /// everything else creates the default through `configStore()` above.
    /// A configured Discogs key is the ordinary library, so the token
    /// stands validated unless a shot asks for the other case.
    ///
    /// The sources follow the token unless a shot names one: a library
    /// with no Discogs token cannot ask Discogs, which is what core would
    /// report, while `discogs` states the case of a reachable source the
    /// person has switched off.
    @MainActor
    public static func makeConfigStore(
        libraryFullWidth: Bool,
        albumHeadDetail: BridgeAlbumHeadDetail = .less,
        pauseBetweenSides: Bool = false,
        castEnabled: Bool = false,
        mcpEnabled: Bool = false,
        identifyAutomatically: Bool = true,
        discogsUsable: Bool = true,
        musicBrainz: BridgeSourceAvailability = .on,
        discogs: BridgeSourceAvailability? = nil,
        discogsTokenStatus: BridgeDiscogsTokenStatus? = nil,
        importWhenIdentified: Bool = false,
        importDestination: BridgeImportDestination = .cloud,
        storage: BridgeStorageLocation? = nil,
        storageAccess: BridgeMemberAccess? = nil,
        savePresets: [BridgeSavePreset] = PreviewData.savePresets,
        lastSavePreset: BridgeSavePreset? = nil
    ) -> ConfigStore {
        let tokenStatus =
            discogsTokenStatus ?? (discogsUsable ? .valid : .notConfigured)
        let catalogs = lookupCatalogs(
            musicBrainz: musicBrainz,
            discogs: discogs ?? (discogsUsable ? .on : .notConfigured)
        )
        let last = lastSavePreset ?? savePresets[0]
        return ConfigStore(
            config: Config(
                bridge: BridgeConfig(
                    libraryId: "lib-preview",
                    libraryPath: "/preview",
                    pauseBetweenSides: pauseBetweenSides,
                    loudness: .album,
                    sidePauseCountdown: .off,
                    maxConcurrentUploads: 3,
                    maxConcurrentDownloads: 3,
                    maxConcurrentTransfers: 8,
                    identifyAutomatically: identifyAutomatically,
                    importWhenIdentified: importWhenIdentified,
                    importDestination: importDestination,
                    lookupCatalogs: catalogs,
                    // As core answers it: whether any catalog is asked.
                    hasSourceToSearch: catalogs.contains {
                        $0.availability == .on
                    },
                    showRemainingTime: false,
                    libraryFullWidth: libraryFullWidth,
                    albumHeadDetail: albumHeadDetail,
                    askBeforeUnpinning: true,
                    saveExtras: PreviewData.saveExtras,
                    castEnabled: castEnabled,
                    castTranscodeFormat: .mp3,
                    mcp: BridgeMcpConfig(enabled: mcpEnabled, port: 47777),
                    subsonic: BridgeSubsonicConfig(
                        enabled: false,
                        port: 4533,
                        username: "",
                        network: .thisMachine
                    ),
                    discogsTokenStatus: tokenStatus,
                    discogsUsable: tokenStatus == .valid
                        || tokenStatus == .unvalidated
                )
            ),
            saving: BridgeSaving(
                savePresets: savePresets,
                canDeleteSavePreset: savePresets.count > 1,
                filenamePattern: exportFilenamePattern(codec: last.codec),
                folderPattern: exportFolderPattern,
                lastSavePreset: last
            ),
            recorded: BridgeRecordedStorage(
                location: storage,
                access: storageAccess
            )
        )
    }

}

extension PreviewData {
    // MARK: - Formats

    /// The file name pattern a new library starts with, for seeding
    /// shot configs (mirrors bae-preferences' default).
    public static func exportFilenamePattern(codec: BridgeSaveCodec)
        -> BridgeSaveFilenamePattern
    {
        BridgeSaveFilenamePattern(
            pieces: [
                .value(value: .trackNumber), .text(text: " "),
                .value(value: .title),
            ],
            note: .preview(parts: [
                .text(text: "04 "), .trackTitle,
                .text(text: "." + bridgeSaveCodecExtension(codec: codec)),
            ]),
            addValues: [
                .artist, .album, .albumYear, .releaseYear, .discNumber,
                .trackTotal,
            ]
        )
    }

    /// The folder name pattern a new library starts with.
    public static let exportFolderPattern = BridgeSaveFolderPattern(
        pieces: [
            .value(value: .artist), .text(text: " - "), .value(value: .album),
        ],
        note: .preview(parts: [.artistName, .text(text: " - "), .albumTitle]),
        addValues: [.albumYear, .releaseYear, .label, .catalogNumber]
    )
    /// The cover and loudness settings a new library starts with: all on.
    public static let saveExtras = BridgeSaveExtras(
        embedCover: true,
        coverFile: true,
        loudnessTags: true
    )
}
