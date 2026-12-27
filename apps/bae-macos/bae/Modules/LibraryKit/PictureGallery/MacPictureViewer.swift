import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The picture picked in the pictures sheet, large, with whose it is and where
/// it is from, then its actions: a kept picture offers Remove and Use as main,
/// a source's picture offers Keep. It is a well the height of the sheet's
/// body, as the board draws it.
struct MacPictureViewer: View {
    @CountsBody(MacPictureViewer.self)
    private var countsBody

    let personId: String
    /// The person's name, which shows under the picture.
    let personName: String
    /// The picked picture, which Remove clears.
    @Binding
    var pick: MacPictureSections.Pick?

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    private static let detailSize: CGFloat = 300

    var body: some View {
        detail
            .frame(width: 400)
            .frame(maxHeight: .infinity, alignment: .top)
            .padding(ThemeSpace.section)
            .background(Theme.well)
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var detail: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            switch pick {
            case .kept(let pictureId):
                SubscriptionReader(
                    id: pictureId,
                    subscribe: { reads.picture(personId, pictureId) },
                    keepsLast: true,
                    content: { answer in
                        if let picture = answer?.value {
                            keptDetail(picture)
                        }
                    }
                )
            case .source(let picked):
                // The last pick stays, with its own flag, until the new pick's
                // flag answers.
                SubscriptionReader(
                    id: picked,
                    subscribe: {
                        reads.sourcePictureKept(personId, picked.url)
                    },
                    keepsLast: true,
                    content: { answer in
                        if let answer {
                            sourceDetail(answer.id, kept: answer.value)
                        }
                    }
                )
            case nil:
                EmptyView()
            }
        }
    }

    /// A source's picture. Discogs' data notice stands in place of the line
    /// that says where a picture is from; Keep says it is not kept.
    private func sourceDetail(
        _ picked: MacPictureSections.SourcePicture,
        kept: Bool
    ) -> some View {
        pickedPicture(
            RemotePicture(address: picked.url),
            from: picked.discogsPage == nil
                ? Text("From \(picked.source.name), not kept") : nil,
            discogsPage: picked.discogsPage
        ) {
            MacKeepSourcePictureButton(
                personId: personId,
                url: picked.url,
                kept: kept
            )
        }
    }

    private func keptDetail(_ picture: BridgePersonPicture) -> some View {
        pickedPicture(
            Artwork(
                imageRef: picture.image,
                pointSize: Self.detailSize,
                cornerRadius: nil
            ),
            from: Text("Kept in your library"),
            discogsPage: picture.discogsPage
        ) {
            MacButton("Remove") {
                pick = nil
                write { try await $0.removePicture($1, picture.pictureId) }
            }
            MacButton("Use as main", kind: .primary) {
                write { try await $0.setMainPicture($1, picture.pictureId) }
            }
            .disabled(picture.isMain)
        }
    }

    /// The picked picture large, under it the person's name, where the
    /// picture is from and Discogs' data notice, then its actions.
    private func pickedPicture(
        _ picture: some View,
        from source: Text?,
        discogsPage: URL?,
        @ViewBuilder actions: () -> some View
    ) -> some View {
        VStack(alignment: .center, spacing: ThemeSpace.compact) {
            picture
                .frame(width: Self.detailSize, height: Self.detailSize)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.cover))
            Text(verbatim: personName)
                .themeText(.heading)
            if let source {
                source
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
            if let discogsPage {
                MacDiscogsDataNotice(page: discogsPage)
            }
            HStack(spacing: ThemeSpace.related) { actions() }
                .padding(.top, ThemeSpace.group)
        }
    }

    // MARK: - Writes

    private func write(
        _ body: @escaping @MainActor (PersonWrites, String) async throws -> Void
    ) {
        PictureWriter.write(
            PictureWriter.Person(writes, personId),
            uiStore,
            counting: commandCount,
            body
        )
    }
}

/// Keep for a source's picture, or Kept, which is off, once the library keeps
/// it. The last pick's button stays on screen while the next pick's flag is
/// asked: the values this view takes don't change then, so SwiftUI does not
/// make the button again.
private struct MacKeepSourcePictureButton: View {
    @CountsBody(MacKeepSourcePictureButton.self)
    private var countsBody

    let personId: String
    let url: String
    let kept: Bool

    @Environment(PersonWrites.self)
    private var writes
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        if kept {
            MacButton("Kept", kind: .primary) {}
                .disabled(true)
        }
        else {
            MacButton("Keep", kind: .primary) {
                PictureWriter.write(
                    PictureWriter.Person(writes, personId),
                    uiStore,
                    counting: commandCount
                ) { try await $0.keepSourcePicture($1, url) }
            }
        }
    }
}
