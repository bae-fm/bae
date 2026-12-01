import BaeKit
import SwiftUI

/// The album page below its bar, for the release it shows: its head with
/// Play and Details, then the release picker, the transfer lines and the
/// tracks under each side's or disc's heading. The cover opens the release's
/// images, a track's Credits opens a sheet, and a release only another
/// device holds names the device in a sheet.
struct AlbumPage: View {
    let detail: BridgeAlbumDetail
    /// The person's rating as the page shows it: a heart they chose shows
    /// before its write returns.
    let rating: BridgeAlbumRating
    /// Show the release `releaseId` names.
    let onPickRelease: (_ releaseId: String) -> Void
    /// Open the Details page of the shown release.
    let onDetails: () -> Void
    /// Open the playlists a track can go into; nil while the person can
    /// make no playlist.
    let onAddToPlaylist: ((_ trackId: String) -> Void)?

    @Environment(Playback.self)
    private var playback
    @State
    private var showsGallery = false
    @State
    private var showsWhere = false
    /// The track whose Credits sheet shows, with its number.
    @State
    private var credits: CreditsTrack?

    var body: some View {
        let shown = detail.shownRelease
        let release = ReleaseDetail(bridge: shown)
        LazyVStack(alignment: .leading, spacing: 0) {
            IosAlbumHeader(
                title: detail.album.title,
                artist: detail.album.artistLine.text,
                year: detail.album.year.map { PressingText.year($0) },
                rating: rating,
                cover: shown.cover.map(ImageContent.libraryImage),
                onDetails: onDetails,
                onCover: shown.galleryItems.isEmpty ? nil : { showsGallery = true },
                unplayable: release.unplayableLine == nil ? nil : { showsWhere = true }
            ) {
                IosButton(Text("Play")) {
                    playback.playRelease(shown.id, nil, false)
                }
            }
            if detail.showsReleaseChoices {
                IosReleasePicker(
                    releases: detail.releases.map(\.name.text),
                    shown: Int(detail.shownReleaseIndex)
                ) { index in
                    onPickRelease(detail.releases[index].id)
                }
            }
            if shown.showsTransferLines {
                ReleaseTransferLines(release: shown)
            }
            ForEach(Array(release.trackGroups.enumerated()), id: \.offset) { _, group in
                let heading = group.side.headingText
                if !heading.isEmpty {
                    IosListHeading(Text(verbatim: heading))
                }
                ForEach(Array(group.tracks.enumerated()), id: \.element.id) { index, track in
                    AlbumTrackRowContainer(
                        track: track,
                        releaseId: shown.id,
                        first: index == 0,
                        onAddToPlaylist: onAddToPlaylist,
                        onCredits: {
                            credits = CreditsTrack(id: track.id, position: track.positionText)
                        }
                    )
                }
            }
        }
        .sheet(
            item: Binding(
                get: { showsWhere ? release.unplayableLine.map(UnplayableSheet.init) : nil },
                set: { showsWhere = $0 != nil }
            )
        ) { $0 }
        .sheet(item: $credits) { track in
            TrackCreditsContainer(trackId: track.id, position: track.position)
        }
        .fullScreenCover(
            isPresented: Binding(
                get: { showsGallery && !shown.galleryItems.isEmpty },
                set: { showsGallery = $0 }
            )
        ) {
            GalleryContainer(
                releaseId: shown.id,
                title: detail.album.title,
                items: shown.galleryItems,
                count: Int(shown.galleryItemCount)
            )
        }
    }
}

/// A track whose Credits sheet shows: its id and its number on the page.
private struct CreditsTrack: Identifiable {
    let id: String
    let position: String
}

/// Where a release only another device holds is: a sheet titled "Not on
/// this device" with Done, and core's words for the device ("On Ana's
/// Mac").
private struct UnplayableSheet: View, Identifiable {
    let line: String

    nonisolated var id: String { line }

    var body: some View {
        IosSheet(Text("Not on this device"), end: .done) {
            IosNote(Text(verbatim: line))
        }
        .presentationDetents([.medium])
    }
}

/// One track of the album page, which reads what plays itself, so a play,
/// pause or track change redraws only the rows it changes.
private struct AlbumTrackRowContainer: View {
    let track: Track
    let releaseId: String
    let first: Bool
    let onAddToPlaylist: ((_ trackId: String) -> Void)?
    let onCredits: () -> Void

    @Environment(Playback.self)
    private var playback
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Queue.self)
    private var queue

    var body: some View {
        let nowPlaying = playbackStore.nowPlaying
        let isCurrent = nowPlaying.trackId == track.id
        IosTrackRow(
            position: track.positionText,
            title: track.title,
            artist: track.displayArtist?.text,
            duration: track.durationLabel,
            current: isCurrent,
            playing: isCurrent && nowPlaying.isPlaying,
            first: first,
            actions: IosTrackRowActions(
                play: {
                    if isCurrent {
                        playback.playPause(for: playbackStore.nowPlaying)
                    }
                    else {
                        playback.playRelease(releaseId, track.id, false)
                    }
                },
                playNext: { queue.addNext([track.id]) },
                addToQueue: { queue.addToQueue([track.id]) },
                addToPlaylist: onAddToPlaylist.map { add in { add(track.id) } },
                credits: onCredits
            )
        )
    }
}
