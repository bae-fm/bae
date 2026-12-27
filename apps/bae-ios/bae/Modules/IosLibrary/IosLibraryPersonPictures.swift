import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The person's pictures sheet, which Browse sources… opens: the kept
/// pictures, then a section for each linked source that shows pictures,
/// which bae fetches as the sheet opens and never stores. Add picture… is
/// at the start of the bar and Done at the end. A tap opens a picture over
/// the whole screen, where a kept picture offers Remove and Use as main and
/// a source's picture offers Keep.
struct IosLibraryPersonPictures: View {
    @CountsBody(IosLibraryPersonPictures.self)
    private var countsBody

    let personId: String

    /// A picture the person opened: one the person keeps, or one a source
    /// shows at an address.
    enum Viewed: Hashable, Identifiable {
        case kept(pictureId: String)
        case source(BridgeFetchedSource, url: String, discogsPage: URL?)

        var id: Self { self }
    }

    @Environment(PersonEditorReads.self)
    private var reads
    @Environment(PersonSources.self)
    private var sources
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var answers = AsyncSubscriptionReader<BridgePersonSourcePictures>()
    @State
    private var viewed: Viewed?
    @State
    private var isPickerShown = false

    /// The sheet for the person `personId`; `viewed` is the picture it
    /// opens on, for a shot.
    init(personId: String, viewed: Viewed? = nil) {
        self.personId = personId
        self._viewed = State(initialValue: viewed)
    }

    var body: some View {
        LiveReadContainer(key: personId, open: { reads.pictures(personId) }) { kept, retry in
            IosSheet(
                Text("Pictures"),
                end: .taskAndDone(Text("Add picture…")) { isPickerShown = true }
            ) {
                ScrollView {
                    if let failure = kept.failure {
                        DetailReadFailure(
                            title: Text("Could not load this person"),
                            error: failure,
                            retry: retry
                        )
                    }
                    else {
                        IosPictureSections(
                            kept: kept.value,
                            sources: answers,
                            openKept: { viewed = .kept(pictureId: $0.pictureId) },
                            openSource: {
                                viewed = .source($0, url: $1.url, discogsPage: $2)
                            }
                        )
                    }
                }
            }
        }
        .addsPictures(to: personId, isPickerShown: $isPickerShown)
        .environmentCover(item: $viewed) { picture in
            PersonPictureViewer(personId: personId, viewed: picture)
        }
        .readTask(id: personId) {
            let (sources, personId) = (sources, personId)
            answers.open(
                counting: commandCount,
                { try await sources.pictures(personId) },
                onError: { [messages] in messages.show($0) }
            )
        }
        .onDisappear { answers.close() }
        .onCovered { answers.suspend() }
        .countsLayout(countsBody)
    }
}
