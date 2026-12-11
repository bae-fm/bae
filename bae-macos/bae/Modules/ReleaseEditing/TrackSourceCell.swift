import BaeKit
import BaeKitViews
import SwiftUI

/// The left cell of a track row: the button that plays the track, then
/// what the track plays from, a file whole or where its CUE sheet's slice
/// starts in the file the sheet's caption names.
struct TrackSourceCell: View {
    @CountsBody(TrackSourceCell.self)
    private var countsBody

    let source: BridgeTrackSource
    let audition: BridgeTrackAudition
    /// The track the row edits, which a library release's row plays from.
    let trackId: String
    let actions: TrackAuditionActions
    private static let auditionLineHeight: CGFloat = 16

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            playButton
            switch source {
            case .file(let name):
                Text(verbatim: name)
                    .themeText(.mono)
                    .cutLine(.fileName)
                    .help(name)
            case .sheetSlice(let start):
                // The entry's number is in the `#` column and its title in
                // the title column; the image it starts in is the caption's.
                TrackStartText(start: start)
            }
            Spacer(minLength: 0)
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var playButton: some View {
        switch audition {
        case .preview(let audition):
            MacAuditionButton(
                isPlaying: audition.previewing,
                height: Self.auditionLineHeight
            ) {
                audition.previewing
                    ? actions.stopPreview() : actions.preview(audition.target)
            }
        case .libraryTrack:
            if let playTrack = actions.playTrack {
                MacAuditionButton(
                    isPlaying: false,
                    height: Self.auditionLineHeight
                ) {
                    playTrack(trackId)
                }
            }
        case .unsaved:
            // A track a save adds plays nothing yet; its column stays, so
            // its file name starts where every other row's does.
            Color.clear
                .frame(
                    width: ThemeIcon.chip.size,
                    height: Self.auditionLineHeight
                )
                .accessibilityHidden(true)
        }
    }
}

extension BridgeMappingFile {
    /// What is wrong with a damaged file, in the user's language; nil for
    /// one that is whole.
    var damageText: String? {
        switch role {
        case .damagedImage:
            localizedCoreString("ui.import.mapping.damaged_image")
        case .damagedAudio(let damage):
            damage.localizedText
        case .audio, .document, .image, .other:
            nil
        }
    }
}
