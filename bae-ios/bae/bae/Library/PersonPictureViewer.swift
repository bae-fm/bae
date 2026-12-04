import BaeKit
import SwiftUI

/// A picture of a person opened from the pictures sheet, over the whole
/// screen. A kept picture offers Remove and Use as main, which the main
/// picture lacks; a source's picture offers Keep, which reads Kept, off,
/// once the library holds a copy. Remove and Use as main close the viewer
/// as they write, and Keep leaves it open.
struct PersonPictureViewer: View {
    let artistId: String
    let viewed: PersonPicturesSheet.Viewed

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(PersonWrites.self)
    private var writes
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss

    var body: some View {
        switch viewed {
        case .kept(let pictureId):
            LiveReadContainer(key: pictureId, open: { reads.picture(artistId, pictureId) }) {
                state,
                retry in
                switch state {
                case .reading:
                    viewer(from: Text("Kept in your library"), actions: []) { IosSpinner() }
                case .failed(let error):
                    viewer(
                        from: Text("Kept in your library"),
                        actions: [.init(label: Text("Retry"), run: retry)]
                    ) { IosSpinner() }
                    .task { messages.show(error) }
                case .read(let picture):
                    if let picture {
                        keptViewer(picture)
                    }
                    else {
                        // Another device removed the picture meanwhile.
                        Color.clear.onAppear { dismiss() }
                    }
                }
            }
        case .source(let source, let url):
            LiveReadContainer(key: url, open: { reads.sourcePictureKept(artistId, url) }) {
                state,
                retry in
                switch state {
                case .failed(let error):
                    viewer(
                        from: Text("From \(source.name), not kept"),
                        actions: [.init(label: Text("Retry"), run: retry)]
                    ) { IosRemotePicture(address: url, cornerRadius: 0) }
                    .task { messages.show(error) }
                case .reading:
                    sourceViewer(source, url: url, isKept: nil)
                case .read(let isKept):
                    sourceViewer(source, url: url, isKept: isKept)
                }
            }
        }
    }

    private func viewer<Picture: View>(
        from: Text,
        actions: [IosPictureViewer<Picture>.Action],
        @ViewBuilder picture: () -> Picture
    ) -> some View {
        IosPictureViewer(from: from, actions: actions, onClose: { dismiss() }, picture: picture)
    }

    private func keptViewer(_ picture: BridgePersonPicture) -> some View {
        let pictureId = picture.pictureId
        let (artistId, remove, setMain) = (artistId, writes.removePicture, writes.setMainPicture)
        return viewer(
            from: Text("Kept in your library"),
            actions: [
                .init(label: Text("Remove")) {
                    dismiss()
                    messages.perform("remove picture \(pictureId) of person \(artistId)") {
                        try await remove(artistId, pictureId)
                    }
                },
                .init(label: Text("Use as main"), off: picture.isMain) {
                    dismiss()
                    messages.perform("make picture \(pictureId) the main picture of \(artistId)") {
                        try await setMain(artistId, pictureId)
                    }
                },
            ]
        ) {
            Artwork(picture.image.map(ImageContent.libraryImage), cornerRadius: 0)
        }
    }

    /// The viewer of a source's picture; `isKept` is nil until the read
    /// answers.
    private func sourceViewer(
        _ source: BridgeFetchedSource,
        url: String,
        isKept: Bool?
    ) -> some View {
        let (artistId, keep) = (artistId, writes.keepSourcePicture)
        return viewer(
            from: Text("From \(source.name), not kept"),
            actions: [
                .init(label: isKept == true ? Text("Kept") : Text("Keep"), off: isKept != false) {
                    messages.perform("keep a picture of person \(artistId)") {
                        try await keep(artistId, url)
                    }
                }
            ]
        ) {
            IosRemotePicture(address: url, cornerRadius: 0)
        }
    }
}
