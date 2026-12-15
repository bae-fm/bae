import BaeKit
import BaeKitServices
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
            MacInlineField(
                placeholder: String(localized: "Album title"),
                value: values.albumTitle,
                name: String(localized: "Album title"),
                fitsValue: true,
                font: ThemeText.title.nsFont,
                editingCommands: editingCommands,
                onCommit: { await writer.setField(.albumTitle, $0) }
            )
            MacAlbumArtistField(
                artist: albumPeople.map { .own(field: $0) } ?? .empty,
                placeholder: String(localized: "Album artist"),
                artistSearch: artistSearch,
                onChange: { assignments in
                    Task { await writer.setAlbumPeople(assignments) }
                },
            )
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            // The album's original year; the pressing's year is under Release.
            MacInlineField(
                placeholder: String(localized: "Album year"),
                value: values.albumYear,
                name: String(localized: "Album year"),
                fitsValue: true,
                font: ThemeText.body.nsFont,
                textColor: NSColor(Theme.textTertiary),
                editingCommands: editingCommands,
                onCommit: { await writer.setField(.albumYear, $0) }
            )
            audioFacts()
            albumRow()
                .padding(.top, ThemeSpace.compact)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
