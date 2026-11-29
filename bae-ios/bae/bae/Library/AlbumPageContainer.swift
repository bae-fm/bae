import BaeKit
import SwiftUI

/// An album's page: its head with Play, then the shown release's tracks
/// under each side's or disc's heading. A track plays from itself, or plays
/// and pauses while it is the current track, and its More adds it next or to
/// the queue.
struct AlbumPageContainer: View {
    let albumId: String
    let back: Text

    @Environment(Library.self)
    private var library

    var body: some View {
        IosDetailScreen(back: back) {
            EmptyView()
        } content: {
            DetailReadContainer(
                id: BridgeAlbumDetailRequest(albumId: albumId, chosenReleaseId: nil),
                open: library.albumDetail
            ) { state, retry in
                switch state {
                case .reading, .missing:
                    EmptyView()
                case .failed(let error):
                    DetailReadFailure(
                        title: Text("Could not load this album"),
                        error: error,
                        retry: retry
                    )
                case .read(let detail):
                    AlbumPage(detail: detail)
                }
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
    }
}

private struct AlbumPage: View {
    let detail: BridgeAlbumDetail

    @Environment(Playback.self)
    private var playback

    var body: some View {
        let shown = detail.shownRelease
        let release = ReleaseDetail(bridge: shown)
        LazyVStack(alignment: .leading, spacing: 0) {
            IosAlbumHeader(
                title: detail.album.title,
                artist: detail.album.artistLine.text,
                year: detail.album.year.map { PressingText.year($0) },
                edition: release.editionLine,
                copy: release.copyLine,
                cover: shown.cover.map(ImageContent.libraryImage),
                unplayable: isOnOtherDevice(shown)
            ) {
                IosButton(Text("Play")) {
                    playback.playRelease(shown.id, nil, false)
                }
            }
            ForEach(Array(release.trackGroups.enumerated()), id: \.offset) { _, group in
                let heading = group.side.headingText
                if !heading.isEmpty {
                    IosListHeading(Text(verbatim: heading))
                }
                ForEach(Array(group.tracks.enumerated()), id: \.element.id) { index, track in
                    AlbumTrackRowContainer(track: track, releaseId: shown.id, first: index == 0)
                }
            }
        }
    }

    private func isOnOtherDevice(_ release: BridgeRelease) -> Bool {
        if case .onOtherDevice = release.playability { return true }
        return false
    }
}

/// One track of the album page, which reads what plays itself, so a play,
/// pause or track change redraws only the rows it changes.
private struct AlbumTrackRowContainer: View {
    let track: Track
    let releaseId: String
    let first: Bool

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
            work: track.works.first.map(workLine),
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
                addToQueue: { queue.addToQueue([track.id]) }
            )
        )
    }

    /// The work a track records, with its composers.
    private func workLine(_ work: BridgeTrackWork) -> String {
        guard let composers = work.composerNames else { return work.title }
        return FactList.joined([work.title, composers])
    }
}
