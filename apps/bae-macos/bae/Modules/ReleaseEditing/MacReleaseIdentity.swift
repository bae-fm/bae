import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

/// The release's cover beside its identity, drawn as a heading that is
/// editable in place.
struct MacReleaseIdentity<Cover: View, AudioFacts: View, AlbumRow: View>: View {
    @CountsBody(MacReleaseIdentity.self)
    private var countsBody

    let values: BridgeRawReleaseEdit
    let albumPeople: BridgeArtistField?
    let writer: ReleaseFieldWriter
    let editingCommands: EditingCommitCommands
    let artistSearch: ArtistSearchOpener
    @ViewBuilder
    let cover: () -> Cover
    @ViewBuilder
    let audioFacts: () -> AudioFacts
    @ViewBuilder
    let albumRow: () -> AlbumRow

    var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.group) {
            // Clipped here so a non-square cover never spills over the
            // identity column.
            cover()
                .frame(
                    width: ReleaseMetadataLayout.coverSize,
                    height: ReleaseMetadataLayout.coverSize
                )
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
            identity
        }
        // The block is one group to VoiceOver (`MacReleaseFields` says why).
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    private var identity: some View {
        VStack(alignment: .leading, spacing: 0) {
            AlbumField(
                field: .albumTitle,
                label: String(localized: "Album title"),
                value: values.albumTitle,
                role: .title,
                textColor: NSColor(Theme.textPrimary),
                editingCommands: editingCommands,
                writer: writer
            )
            AlbumArtistLine(
                albumPeople: albumPeople,
                artistSearch: artistSearch,
                writer: writer
            )
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            // The album's original year; the pressing's year is under Release.
            AlbumField(
                field: .albumYear,
                label: String(localized: "Album year"),
                value: values.albumYear,
                role: .body,
                textColor: NSColor(Theme.textTertiary),
                editingCommands: editingCommands,
                writer: writer
            )
            audioFacts()
            albumRow()
                .padding(.top, ThemeSpace.compact)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// One album-level field of the identity, which writes what is typed through
/// the release's writer. Two are equal when they show the same; the writer
/// names the release alone, so it stays out of the comparison, and a run of
/// the identity that changes another field runs no body here.
private struct AlbumField: View, @MainActor Equatable {
    @CountsBody(AlbumField.self)
    private var countsBody

    let field: BridgeCandidateEditField
    /// The placeholder, which also names the field to assistive technology.
    let label: String
    let value: String
    let role: ThemeText
    let textColor: NSColor
    let editingCommands: EditingCommitCommands
    let writer: ReleaseFieldWriter

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.field == rhs.field && lhs.label == rhs.label
            && lhs.value == rhs.value && lhs.role == rhs.role
            && lhs.textColor == rhs.textColor
            && lhs.editingCommands === rhs.editingCommands
    }

    var body: some View {
        // The body is one view that counts its own work.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacInlineField(
            placeholder: label,
            value: value,
            name: label,
            fitsValue: true,
            role: role,
            textColor: textColor,
            editingCommands: editingCommands,
            changeTasks: writer.changeTasks,
            onCommit: { await writer.setField(field, $0) }
        )
    }
}

/// The album artists of the identity, which writes the picked people through
/// the release's writer. Two are equal when they show the same artists.
private struct AlbumArtistLine: View, @MainActor Equatable {
    @CountsBody(AlbumArtistLine.self)
    private var countsBody

    @Environment(\.commandCount)
    private var commandCount

    /// The album artists, each with its badge, as core's read found them;
    /// `nil` while the album names none.
    let albumPeople: BridgeArtistField?
    let artistSearch: ArtistSearchOpener
    let writer: ReleaseFieldWriter

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.albumPeople == rhs.albumPeople
    }

    var body: some View {
        // The body is one view that counts its own work.
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacAlbumArtistField(
            artist: albumPeople.map { .own(field: $0) } ?? .empty,
            placeholder: String(localized: "Album artist"),
            artistSearch: artistSearch,
            onChange: { edit in
                writer.changeTasks.start(counting: commandCount) {
                    await writer.editAlbumPeople(edit)
                }
            },
        )
    }
}
