import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The one release editor, in the import pane and in the album's Edit
/// release sheet: Identify and the action row over the card, which holds the
/// cover, the album and pressing fields, the album picker and the records
/// with Unlink; then the release's images, its track table and its Files
/// list. The two hosts differ only in the action row.
struct MacReleaseEditor<Search: View>: View {
    @CountsBody(MacReleaseEditor.self)
    private var countsBody

    let actionRow: ReleaseEditorActionRow
    let commands: ReleaseEditorCommands
    let card: ReleaseEditorCard
    /// What ends the card: the release's catalog records and Discogs' data
    /// notice.
    let catalogs: Reading<ReleaseEditorCatalogs>
    let tracks: ReleaseEditorTracks
    let editingCommands: EditingCommitCommands
    /// Whether the person can edit and identify the release now; the
    /// records' links stay live either way. Each part the editor disables
    /// calls it in a modifier of its own (`enabled(while:)`), so a change
    /// runs the bodies of the controls that dim and not of the editor around
    /// them.
    let editable: Reading<Bool>
    /// Whether identification's results show in place of the card.
    let searching: Bool
    /// Identification's results, which replace the card while `searching`.
    @ViewBuilder
    let search: () -> Search

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            if searching {
                search()
            }
            else {
                ReleaseEditorCardView(
                    actionRow: actionRow,
                    commands: commands,
                    card: card,
                    catalogs: catalogs,
                    editingCommands: editingCommands,
                    editable: editable
                )
            }
            ImagesSection(tracks: tracks)
            TrackTableSection(
                tracks: tracks,
                editingCommands: editingCommands
            )
            .enabled(while: editable)
            FilesSection(tracks: tracks)
                .enabled(while: editable)
        }
        .countsLayout(countsBody)
    }
}

/// The release's images. The section reads them in its own body, so a change
/// to them redraws the section alone. Two sections are equal when they draw
/// the same images, so a run of the editor that changes none runs no body
/// here.
private struct ImagesSection: View, @MainActor Equatable {
    @CountsBody(ImagesSection.self)
    private var countsBody

    let tracks: ReleaseEditorTracks

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.tracks.images() == rhs.tracks.images()
    }

    var body: some View {
        Group {
            if let images = tracks.images() {
                MacImportImages(images: images)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The track table, which reads the sides in its own body. Two sections are
/// equal when they draw the same sides for the same edits; the table's
/// actions name the release alone, so they stay out of the comparison.
private struct TrackTableSection: View, @MainActor Equatable {
    @CountsBody(TrackTableSection.self)
    private var countsBody

    let tracks: ReleaseEditorTracks
    let editingCommands: EditingCommitCommands

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.editingCommands === rhs.editingCommands
            && lhs.tracks.sides() == rhs.tracks.sides()
    }

    var body: some View {
        Group {
            if let sides = tracks.sides() {
                MacImportTable(
                    sides: sides,
                    actions: tracks.actions,
                    editingCommands: editingCommands
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The Files list, which reads the files in its own body. Two lists are
/// equal when they draw the same files.
private struct FilesSection: View, @MainActor Equatable {
    @CountsBody(FilesSection.self)
    private var countsBody

    let tracks: ReleaseEditorTracks

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.tracks.files() == rhs.tracks.files()
    }

    var body: some View {
        Group {
            if let files = tracks.files() {
                MacReleaseFiles(
                    rows: files,
                    onOpenDocument: tracks.actions.sheetCaption.open,
                    sheetActions: tracks.actions.sheetCaption
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// The release editor's action row, the one part its two hosts draw
/// differently.
enum ReleaseEditorActionRow: Equatable {
    /// An import's: how many rows nobody named, where the import goes and
    /// Import, with the folder's check under the row; `nil` while the draft
    /// is blank and there is nothing to import.
    case importing(ImportCommitControls?)
    /// A form's: Cancel and Save, with the step of a catalog apply and why
    /// the form can't be saved under the row.
    case saving(ReleaseSaveRow)

    /// Two rows are equal when they draw the same: an import's when its
    /// controls show the same, and a form's always, since its controls and
    /// notices read the form in their own bodies.
    static func == (lhs: Self, rhs: Self) -> Bool {
        switch (lhs, rhs) {
        case (.importing(let lhs), .importing(let rhs)): lhs == rhs
        case (.saving, .saving): true
        case (.importing, .saving), (.saving, .importing): false
        }
    }

    var metadataConfirmationRole: MacAlertButton.Role {
        switch self {
        case .importing: .destructive
        case .saving: .regular
        }
    }
}

/// A form's action row: Cancel and Save, the network read an apply waits
/// on while it runs, and the failure of the last save or check. The row and
/// its notices read each in their own body, so a change to one redraws that
/// leaf alone and not the editor around it.
struct ReleaseSaveRow {
    let controls: @MainActor () -> ReleaseEditControls
    let applying: @MainActor () -> CatalogApplying?
    let notice: @MainActor () -> DisplayError?
}

/// A command in the release editor's Metadata menu, in both of its hosts.
/// Each replaces the values the person has, so the editor asks before
/// running it.
enum ReleaseMetadataCommand: CaseIterable, Identifiable {
    /// Replace the values with what the release's own files say.
    case resetToFileMetadata
    case clearMetadata

    var id: Self { self }

    var title: String {
        switch self {
        case .resetToFileMetadata: String(localized: "Reset to file metadata")
        case .clearMetadata: String(localized: "Clear metadata")
        }
    }

    /// What the confirmation asks.
    var question: String {
        switch self {
        case .resetToFileMetadata: String(localized: "Reset to file metadata?")
        case .clearMetadata: String(localized: "Clear metadata?")
        }
    }

    /// What the confirmation says the command changes and keeps.
    var consequence: String {
        switch self {
        case .resetToFileMetadata:
            String(
                localized:
                    "Replace metadata with what the files, sheets and folder say about the release. Tracks and audio assignments will remain unchanged."
            )
        case .clearMetadata:
            String(
                localized:
                    "The tracks and their audio files stay as they are."
            )
        }
    }

    /// Run the command through the host's action for it.
    func run(
        resetToFileMetadata: () -> Void,
        clearMetadata: () -> Void
    ) {
        switch self {
        case .resetToFileMetadata: resetToFileMetadata()
        case .clearMetadata: clearMetadata()
        }
    }
}

/// What the editor's own controls do, beside the fields: identify the
/// release, run the Metadata menu's commands, and unlink its records.
struct ReleaseEditorCommands {
    /// Identify the release from its files, showing the results.
    let identifyAutomatically: () -> Void
    /// Show the typed search, starting nothing.
    let search: () -> Void
    /// Run a command of the Metadata menu once the person confirms it.
    let metadataCommand: (ReleaseMetadataCommand) -> Void
    /// Drop the link and its records.
    let unlink: () -> Void
    /// Whether Automatic, Search and the menu take input, which a read or a
    /// save in flight stops; the identify bar calls it in a modifier of its
    /// own.
    let identifyEnabled: Reading<Bool>
}

/// What the card shows and where its edits go.
struct ReleaseEditorCard {
    /// The values the fields show. Each part of the card is a closure that
    /// the view that draws it calls in its own body, so a change to one part
    /// redraws that view alone and not the editor around it.
    let values: @MainActor () -> BridgeRawReleaseEdit
    /// The media and details the pressing's Add menus offer, as core's read
    /// hands them beside the values.
    let pressingOffers: @MainActor () -> BridgePressingOffers
    /// The album artists, each with its badge, as core's read found them;
    /// `nil` while the album names none.
    let albumPeople: @MainActor () -> BridgeArtistField?
    let writer: ReleaseFieldWriter
    let cover: ReleaseCover
    /// The audio's codec, rate, depth and channels; `nil` where nothing has
    /// read the files.
    let sourceAudio: @MainActor () -> BridgeSourceAudioSummary?
    /// The album the release files under; `nil` while the draft is blank
    /// and files under nothing yet.
    let album: @MainActor () -> BridgeDraftAlbum?
    let albumActions: DraftAlbumActions
}

/// What the card shows of the catalogs that describe the release.
struct ReleaseEditorCatalogs: Equatable {
    /// Every catalog record that describes the release, the applied
    /// catalog's first; `nil` while none does, and the card then draws no
    /// records line and no Unlink.
    let records: [BridgeReleaseRecord]?
    /// The page the Discogs data notice under the records opens; `nil` where
    /// the card shows no Discogs data.
    let discogsPage: URL?
    /// The candidate's catalog link, which can name an album without its
    /// pressing.
    let link: BridgeReleaseLink?
}

/// The card's cover and what it does: a click opens Change cover, and a
/// folder image dropped on it becomes the cover where the host takes one.
struct ReleaseCover {
    let content: @MainActor () -> ImageContent?
    /// Open Change cover; `nil` where there is no artwork to pick from.
    let onEdit: (() -> Void)?
    /// What a drop of a folder image does; `nil` where the cover takes none.
    let drop: ReleaseCoverDrop?
}

/// The drop of a folder image on the cover.
struct ReleaseCoverDrop {
    /// Whether the cover takes a drop now. The cover calls it as a drag
    /// reaches it and as the drop comes, so a change runs no body.
    let enabled: Reading<Bool>
    /// Send the image, by its file id, for core to make the cover or refuse.
    let send: (String) -> Void
    /// Shows that a drop's items failed to load.
    let failed: @MainActor (DisplayError) -> Void
}

/// What the editor shows under its card: the release's images, its track
/// table and its Files list, and what their controls do.
struct ReleaseEditorTracks {
    /// The release's images; `nil` where there are none to show. Each part
    /// is a closure that its section calls in its own body.
    let images: @MainActor () -> [ImportImage]?
    /// The track table's sides; `nil` while the release has no track.
    let sides: @MainActor () -> [BridgeTrackTableSide]?
    /// The files no track plays from; `nil` while there are none.
    let files: @MainActor () -> [BridgeMappingFileRow]?
    let actions: ReleaseTrackTableActions
}

/// The catalogs' records line with Unlink and Discogs' data notice under it,
/// which reads the catalogs in its own body. Two sections are equal when
/// they draw the same catalogs and the same Unlink; the unlink action names
/// the release alone, so it stays out of the comparison.
private struct RecordsSection: View, @MainActor Equatable {
    @CountsBody(RecordsSection.self)
    private var countsBody

    let catalogs: Reading<ReleaseEditorCatalogs>
    let unlink: () -> Void
    let editable: Reading<Bool>

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.catalogs == rhs.catalogs && lhs.editable == rhs.editable
    }

    var body: some View {
        let shown = catalogs()
        return Group {
            if shown.records != nil || shown.discogsPage != nil {
                VStack(alignment: .leading, spacing: ThemeSpace.related) {
                    if let records = shown.records {
                        line(records, link: shown.link)
                    }
                    if let page = shown.discogsPage {
                        MacDiscogsDataNotice(page: page)
                    }
                }
                .padding(.top, ThemeSpace.related + ThemeSpace.hairline)
                .overlay(alignment: .top) { MacDivider() }
            }
        }
        .countsLayout(countsBody)
    }

    private func line(
        _ records: [BridgeReleaseRecord],
        link: BridgeReleaseLink?
    ) -> some View {
        HStack(spacing: ThemeSpace.related + ThemeSpace.line) {
            MacRecordLinks(records: records)
            if case .albumWithoutPressing = link {
                Text("Pressing unknown")
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .fixedSize()
            }
            Spacer(minLength: ThemeSpace.group)
            MacButton(kind: .plain, action: unlink) {
                Text("Unlink")
                    .themeText(.body)
            }
            .accent()
            .help(
                "Stop linking the release to these catalog records. The metadata stays as it is."
            )
            .enabled(while: editable)
        }
    }
}

/// The editor's card: the identify bar and the action row, their notices,
/// the header, and the records with Unlink.
private struct ReleaseEditorCardView: View {
    @CountsBody(ReleaseEditorCardView.self)
    private var countsBody

    let actionRow: ReleaseEditorActionRow
    let commands: ReleaseEditorCommands
    let card: ReleaseEditorCard
    let catalogs: Reading<ReleaseEditorCatalogs>
    let editingCommands: EditingCommitCommands
    let editable: Reading<Bool>

    @Environment(Library.self)
    private var library
    /// The Metadata menu's command the card is asking about.
    @State
    private var confirming: ReleaseMetadataCommand?

    var body: some View {
        Group {
            VStack(
                alignment: .leading,
                spacing: ReleaseMetadataLayout.blockSpacing
            ) {
                MacIdentifyBar(
                    spacing: ThemeSpace.related,
                    identifyEnabled: identifyEnabled,
                    onAutomatic: commands.identifyAutomatically,
                    onSearch: commands.search,
                    onMetadataCommand: { confirming = $0 },
                    trailing: { ReleaseEditorActionControls(row: actionRow) }
                )
                .enabled(while: barEnabled)
                notices
                CardHeader(
                    card: card,
                    editingCommands: editingCommands,
                    artistSearch: library.artistSearch
                )
                .enabled(while: editable)
                // The catalogs that describe the release end the card, under
                // their own divider, beside the way to unlink them, with
                // Discogs' data notice under them.
                RecordsSection(
                    catalogs: catalogs,
                    unlink: commands.unlink,
                    editable: editable
                )
            }
            .padding(.vertical, ThemeSpace.edge)
            .padding(.horizontal, ThemeSpace.section)
            .frame(maxWidth: .infinity, alignment: .leading)
            .card()
            .macAlert(item: $confirming) { command in
                (
                    MacAlertWords(
                        command.question,
                        message: command.consequence
                    ),
                    [
                        MacAlertButton(
                            command.title,
                            role: actionRow.metadataConfirmationRole
                        ) { commands.metadataCommand(command) },
                        MacAlertButton(
                            String(localized: "Cancel"),
                            role: .cancel
                        ),
                    ]
                )
            }
        }
        .countsLayout(countsBody)
    }

    /// Whether the identify controls take input: while the person can edit
    /// the release and identify it.
    private var identifyEnabled: Reading<Bool> {
        let (editable, identify) = (editable, commands.identifyEnabled)
        return .live { editable() && identify() }
    }

    /// Whether the bar as a whole takes input. An import's commit row turns
    /// off with the card. A saved release's Cancel and Save turn off on
    /// their own.
    private var barEnabled: Reading<Bool> {
        switch actionRow {
        case .importing: editable
        case .saving: .value(true)
        }
    }

    @ViewBuilder
    private var notices: some View {
        switch actionRow {
        case .importing(let commit):
            // What stops the import, in a notice under the row that offers
            // it.
            if let folderCheck = commit?.folderCheck?.localizedText {
                MacNotice(
                    title: folderCheck,
                    advice: nil,
                    error: nil,
                    tone: .warning
                )
            }
            if let leftOut = commit?.leftOutAudio {
                LeftOutAudioNotice(
                    leftOut: leftOut,
                    pickAnother: commands.search
                )
                .enabled(while: editable)
            }
        case .saving(let row):
            SaveRowNotices(row: row)
        }
    }
}

/// The identify bar's trailing controls of the action row: an import's commit
/// row, or a form's Cancel and Save. Two are equal when their rows are, so a
/// run of the card that changes neither runs no body of the bar.
private struct ReleaseEditorActionControls: View, @MainActor Equatable {
    @CountsBody(ReleaseEditorActionControls.self)
    private var countsBody

    let row: ReleaseEditorActionRow

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.row == rhs.row
    }

    var body: some View {
        // The body is one view that counts its own work.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        switch row {
        case .importing(let commit):
            if let commit {
                ImportCommitRow(commit: commit)
            }
        case .saving(let row):
            SaveRowControls(row: row)
        }
    }
}

/// The warning that the import leaves audio files out, naming each, with the
/// way to pick another release.
private struct LeftOutAudioNotice: View {
    @CountsBody(LeftOutAudioNotice.self)
    private var countsBody

    let leftOut: BridgeLeftOutAudio
    /// Show the typed search.
    let pickAnother: () -> Void

    var body: some View {
        MacNotice(
            title: String(localized: "Audio left out"),
            advice: advice,
            listed: leftOut.files,
            tone: .warning,
            action: ErrorAction("Pick another release…", perform: pickAnother)
        )
        .countsLayout(countsBody)
    }

    private var advice: String {
        leftOut.fileCount == 1
            ? String(
                localized:
                    "No track on this release matches this file, so it stays out of your library. To import it, pick another release."
            )
            : String(
                localized:
                    "No track on this release matches these files, so they stay out of your library. To import them, pick another release."
            )
    }
}

/// A form's Cancel and Save, read in their own body.
private struct SaveRowControls: View {
    @CountsBody(SaveRowControls.self)
    private var countsBody

    let row: ReleaseSaveRow

    var body: some View {
        row.controls()
            .countsLayout(countsBody)
    }
}

/// The step of a catalog apply and the failure of the last save or check,
/// read in their own body.
private struct SaveRowNotices: View {
    @CountsBody(SaveRowNotices.self)
    private var countsBody

    let row: ReleaseSaveRow

    var body: some View {
        Group {
            if let applying = row.applying() {
                CatalogApplyStepLine(apply: applying.apply)
            }
            if let notice = row.notice() {
                MacNotice(error: notice)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .countsLayout(countsBody)
    }
}

/// The editable header over the card's values. The header reads the values
/// in its own body, so a change to them redraws the header alone and not the
/// editor around it. The card disables the header, its album picker with
/// it, while the form can't be edited.
private struct CardHeader: View {
    @CountsBody(CardHeader.self)
    private var countsBody

    let card: ReleaseEditorCard
    let editingCommands: EditingCommitCommands
    let artistSearch: ArtistSearchOpener

    var body: some View {
        ReleaseMetadataHeader(
            values: card.values(),
            pressingOffers: card.pressingOffers(),
            albumPeople: card.albumPeople(),
            writer: card.writer,
            editingCommands: editingCommands,
            artistSearch: artistSearch,
            cover: {
                ReleaseCoverWell(
                    coverContent: card.cover.content(),
                    onEditCover: card.cover.onEdit,
                    drop: card.cover.drop
                )
            },
            audioFacts: {
                if let sourceAudio = card.sourceAudio() {
                    SourceAudioLine(sourceAudio: sourceAudio)
                }
            },
            albumRow: {
                if let album = card.album() {
                    MacAlbumPicker(
                        album: album,
                        actions: card.albumActions
                    )
                }
            }
        )
        .countsLayout(countsBody)
    }
}

/// The card's cover, or a plain tile where the release has none. A click
/// opens Change cover when there is artwork to pick from, and a folder image
/// dropped on it becomes the cover where the host takes one. Two wells are
/// equal when they draw the same cover and take the same click and drop; the
/// actions name the release alone, so they stay out of the comparison.
struct ReleaseCoverWell: View, @MainActor Equatable {
    @CountsBody(ReleaseCoverWell.self)
    private var countsBody

    let coverContent: ImageContent?
    /// Open Change cover; `nil` where there is no artwork to pick from.
    let onEditCover: (() -> Void)?
    /// What a drop of a folder image does; `nil` where the well takes none.
    let drop: ReleaseCoverDrop?

    static let coverSize = ReleaseMetadataLayout.coverSize

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.coverContent == rhs.coverContent
            && (lhs.onEditCover == nil) == (rhs.onEditCover == nil)
            && lhs.drop?.enabled == rhs.drop?.enabled
    }

    @State
    private var dropTargeted = false

    var body: some View {
        // The cover is shown large over the release's other pictures.
        Artwork(
            content: coverContent,
            pointSize: Self.coverSize,
            cornerRadius: nil,
            turn: .focused
        )
        .frame(width: Self.coverSize, height: Self.coverSize)
        .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
        .contentShape(Rectangle())
        .onTapGesture {
            onEditCover?()
        }
        .accessibilityAddTraits(onEditCover == nil ? [] : .isButton)
        .accessibilityLabel(Text("Change cover"))
        .accessibilityHidden(onEditCover == nil)
        .overlay {
            RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                .stroke(
                    Theme.accent,
                    lineWidth: dropTargeted ? 3 : 0
                )
        }
        .takesDroppedText(
            isTargeted: Binding(
                get: { dropTargeted },
                set: { dropTargeted = $0 && drop?.enabled() == true }
            ),
            accepts: { drop?.enabled() == true },
            failed: { drop?.failed($0) },
            then: { fileIds in
                // The folder can stop taking changes while the drop loads.
                guard let drop, drop.enabled(), let fileId = fileIds.first
                else { return }
                drop.send(fileId)
            }
        )
        .countsLayout(countsBody)
    }
}
