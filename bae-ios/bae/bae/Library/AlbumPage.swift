import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("AlbumPage")

/// The album page below its bar, for the release it shows: its head with
/// Play, then each block core gives it, in order: the release picker, the
/// catalog links, the transfer lines, the tracks under each side's or
/// disc's heading, the credits, the other files and the audio line. The
/// cover opens the release's images.
struct AlbumPage: View {
    let detail: BridgeAlbumDetail
    /// The person's rating as the page shows it: a heart they chose shows
    /// before its write returns.
    let rating: BridgeAlbumRating
    /// Show the release `releaseId` names.
    let onPickRelease: (_ releaseId: String) -> Void

    @Environment(Playback.self)
    private var playback
    @State
    private var showsGallery = false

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
                rating: rating,
                cover: shown.cover.map(ImageContent.libraryImage),
                onCover: shown.galleryItems.isEmpty ? nil : { showsGallery = true },
                unplayable: release.unplayableLine != nil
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
            if shown.hasRecords {
                IosRecordLinks(recordLinks(shown.records))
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
                    AlbumTrackRowContainer(track: track, releaseId: shown.id, first: index == 0)
                }
            }
            if !release.credits.isEmpty {
                IosAlbumCredits(
                    release.credits.map {
                        IosAlbumCredit(role: $0.role.text, names: $0.artists.text)
                    }
                )
            }
            if shown.hasOtherFiles {
                IosReleaseFiles(
                    shown.otherFiles.map { IosReleaseFile(name: $0.name, kind: $0.kind.text) }
                )
            }
            if let audio = release.sourceAudio {
                IosAlbumAudio(audio.text, spoken: audio.spokenText)
            }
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

    /// Each catalog's name and page. Core gives each record its page's
    /// address, so one that does not parse is a bug, which is logged and
    /// left out.
    private func recordLinks(_ records: [BridgeReleaseRecord]) -> [IosRecordLink] {
        records.compactMap { record in
            guard let url = URL(string: record.url) else {
                logger.error("A record's page is not an address: \(record.url)")
                return nil
            }
            return IosRecordLink(name: bridgeCatalogName(catalog: record.catalog), url: url)
        }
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
