import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// A picture of a person opened from the pictures sheet, over the whole
/// screen. A kept picture offers Remove and Use as main, which the main
/// picture lacks; a source's picture offers Keep, which reads Kept, off,
/// once the library holds a copy. Remove and Use as main close the viewer
/// as they write, and Keep leaves it open.
struct PersonPictureViewer: View {
    @CountsBody(PersonPictureViewer.self)
    private var countsBody

    let personId: String
    let viewed: IosLibraryPersonPictures.Viewed

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(PersonWrites.self)
    private var writes
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.dismiss)
    private var dismiss

    var body: some View {
        Group {
            switch viewed {
            case .kept(let pictureId):
                LiveReadContainer(key: pictureId, open: { reads.picture(personId, pictureId) }) {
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
            case .source(let source, let url, let discogsPage):
                // Discogs' data notice stands in place of the line that says
                // where the picture is from; Keep says it is not kept.
                let from: Text? =
                    discogsPage == nil ? Text("From \(source.name), not kept") : nil
                LiveReadContainer(key: url, open: { reads.sourcePictureKept(personId, url) }) {
                    state,
                    retry in
                    switch state {
                    case .failed(let error):
                        viewer(
                            from: from,
                            discogsPage: discogsPage,
                            actions: [.init(label: Text("Retry"), run: retry)]
                        ) { IosRemotePicture(address: url, cornerRadius: 0) }
                        .task { messages.show(error) }
                    case .reading:
                        sourceViewer(from: from, discogsPage: discogsPage, url: url, isKept: nil)
                    case .read(let isKept):
                        sourceViewer(
                            from: from,
                            discogsPage: discogsPage,
                            url: url,
                            isKept: isKept
                        )
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func viewer<Picture: View>(
        from: Text?,
        discogsPage: URL? = nil,
        actions: [IosPictureViewer<Picture>.Action],
        @ViewBuilder picture: () -> Picture
    ) -> some View {
        IosPictureViewer(
            from: from,
            discogsPage: discogsPage,
            actions: actions,
            onClose: { dismiss() },
            picture: picture
        )
    }

    private func keptViewer(_ picture: BridgePersonPicture) -> some View {
        let pictureId = picture.pictureId
        let (personId, remove, setMain) = (personId, writes.removePicture, writes.setMainPicture)
        return viewer(
            from: Text("Kept in your library"),
            discogsPage: picture.discogsPage,
            actions: [
                .init(label: Text("Remove")) {
                    dismiss()
                    messages.perform("remove picture \(pictureId) of person \(personId)") {
                        try await remove(personId, pictureId)
                    }
                },
                .init(label: Text("Use as main"), off: picture.isMain) {
                    dismiss()
                    messages.perform("make picture \(pictureId) the main picture of \(personId)") {
                        try await setMain(personId, pictureId)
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
        from: Text?,
        discogsPage: URL?,
        url: String,
        isKept: Bool?
    ) -> some View {
        let (personId, keep) = (personId, writes.keepSourcePicture)
        return viewer(
            from: from,
            discogsPage: discogsPage,
            actions: [
                .init(label: isKept == true ? Text("Kept") : Text("Keep"), off: isKept != false) {
                    messages.perform("keep a picture of person \(personId)") {
                        try await keep(personId, url)
                    }
                }
            ]
        ) {
            IosRemotePicture(address: url, cornerRadius: 0)
        }
    }
}
