import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("AlbumPage")

/// The album page below its bar, for the release it shows: its head with
/// Play, then each block core gives it, in order: the release picker, the
/// catalog links, the transfer lines, the tracks under each side's or
/// disc's heading, the credits, the other files and the audio line. The
/// cover opens the release's images, and a release only another device
/// holds names the device in a sheet.
struct AlbumPage: View {
    let detail: BridgeAlbumDetail
    /// The person's rating as the page shows it: a heart they chose shows
    /// before its write returns.
    let rating: BridgeAlbumRating
    /// Show the release `releaseId` names.
    let onPickRelease: (_ releaseId: String) -> Void
    /// Open the playlists a track can go into; nil while the person can
    /// make no playlist.
    let onAddToPlaylist: ((_ trackId: String) -> Void)?

    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @Environment(\.openURL)
    private var openURL
    @State
    private var showsGallery = false
    @State
    private var showsWhere = false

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
            if shown.hasRecords {
                IosRecordLinks(
                    shown.records.map {
                        IosRecordLink(name: bridgeCatalogName(catalog: $0.catalog), address: $0.url)
                    },
                    open: openRecord
                )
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
                        onAddToPlaylist: onAddToPlaylist
                    )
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
        .sheet(
            item: Binding(
                get: { showsWhere ? release.unplayableLine.map(UnplayableSheet.init) : nil },
                set: { showsWhere = $0 != nil }
            )
        ) { $0 }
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

    /// Open a catalog's page in the browser. Core gives each record its
    /// page's address, so one that does not parse is a bug: bae reports it
    /// and shows it.
    private func openRecord(_ record: IosRecordLink) {
        guard let url = URL(string: record.address) else {
            let bug = logger.reportBug(
                operation: "open the \(record.name) page",
                detail: "the record's page is not an address: \(record.address)",
                to: bugReports
            )
            messages.show(bug)
            return
        }
        openURL(url)
    }
}

/// Where a release only another device holds is: a sheet titled "Not on
/// this device" with Done, and core's words for the device ("On Ana's
/// Mac").
private struct UnplayableSheet: View, Identifiable {
    let line: String

    var id: String { line }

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
                addToQueue: { queue.addToQueue([track.id]) },
                addToPlaylist: onAddToPlaylist.map { add in { add(track.id) } }
            )
        )
    }

    /// The work a track records, with its composers.
    private func workLine(_ work: BridgeTrackWork) -> String {
        guard let composers = work.composerNames else { return work.title }
        return FactList.joined([work.title, composers])
    }
}
