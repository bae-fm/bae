import BaeKit
import SwiftUI

/// The playlists a track can go into, from a track's Add to playlist…: a
/// sheet titled Add to playlist, with New playlist… first, which makes a
/// playlist holding the track and closes both sheets, then each of the
/// person's own playlists, a tap on which adds the track at its end and
/// closes the sheet. While the playlists are read the sheet shows a
/// spinner, and a failed read shows why with Retry.
struct AddToPlaylistSheet: View, Identifiable {
    let trackId: String
    /// The read of whether the person can make a playlist, whose failure the
    /// sheet shows above the playlists.
    let canCreate: LiveReadState<Bool>
    let retry: () -> Void

    nonisolated var id: String { trackId }

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss
    @State
    private var creating = false

    var body: some View {
        IosSheet(Text("Add to playlist"), end: .cancel) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSection {
                        IosList {
                            IosRow(
                                Text("New playlist…"),
                                look: .action,
                                lead: .symbol("plus"),
                                press: .runs { creating = true }
                            )
                        }
                    }
                    if let error = canCreate.failure {
                        IosNotice(
                            Text(verbatim: error.line),
                            tone: .danger,
                            look: .quiet,
                            primary: error.offersRetry
                                ? IosNoticeButton(label: Text("Retry"), action: retry) : nil
                        )
                        .padding(.horizontal, ThemeSpace.edge)
                        .padding(.top, ThemeSpace.related)
                    }
                    targets
                        .padding(.top, ThemeSpace.related)
                }
            }
        }
        .presentationDetents([.medium, .large])
        .sheet(isPresented: $creating) {
            let writes = library.playlistWrites
            let trackId = trackId
            PlaylistSheet(title: Text("New playlist")) { name, sharing in
                _ = try await writes.createOfPicked(
                    .release,
                    name,
                    sharing,
                    [trackId]
                )
                // Closing this sheet closes the New playlist sheet over it.
                dismiss()
            }
        }
    }

    /// The person's own playlists, read while the sheet shows.
    private var targets: some View {
        LiveReadContainer(open: library.playlistAddTargets) { playlists, retry in
            switch playlists {
            case .reading:
                IosSpinner()
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.vertical, ThemeSpace.group)
            case .failed(let error):
                IosNotice(
                    Text(verbatim: error.line),
                    tone: .danger,
                    look: .quiet,
                    primary: error.offersRetry
                        ? IosNoticeButton(label: Text("Retry"), action: retry) : nil
                )
                .padding(.horizontal, ThemeSpace.edge)
            case .read(let targets):
                ForEach(targets.playlists, id: \.id) { playlist in
                    IosLibraryRow(
                        title: playlist.name,
                        subtitle: FactList.joined([
                            playlist.trackCount.localizedLine, playlist.sharing.label,
                        ]),
                        art: .playlist(playlist.cover)
                    ) {
                        add(to: playlist.id)
                    }
                }
            }
        }
    }

    private func add(to playlistId: String) {
        let writes = library.playlistWrites
        let trackId = trackId
        messages.perform("add track \(trackId) to playlist \(playlistId)") {
            try await writes.appendTracks(playlistId, [trackId])
        }
        dismiss()
    }
}

extension LiveReadState<Bool> {
    /// Whether a track's menu offers Add to playlist…: unless the read of
    /// whether the person can make a playlist says they cannot. While the
    /// read answers, or after it failed, the menu offers it, and the sheet
    /// shows the wait or the failure of its own read.
    var offersAddToPlaylist: Bool {
        if case .read(let canCreate) = self { return canCreate }
        return true
    }
}
