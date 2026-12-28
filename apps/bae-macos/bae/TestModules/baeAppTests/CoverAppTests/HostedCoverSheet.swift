import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The Change cover sheet of a release over a fake core, wired to the release
/// editor's service as the editor wires it, in a window of its own that Done
/// takes it out of.
@MainActor
struct HostedCoverSheet {
    static let releaseId = "release"
    private static let size = NSSize(width: 960, height: 700)

    let component: HostedComponent
    let core: FakeAppHandle
    /// The stack the sheet's lightbox opens on.
    let modals: ModalWindows
    /// What the app's alerts show.
    let uiStore: UiStore
    /// The release's pictures, as the core has them.
    private let gallery: Recorded<BridgeReleaseGallery>
    /// The addresses the sheet and its lightbox opened.
    let openedLinks: OpenedLinks

    var answers: OwedAnswers { component.answers }
    var window: NSWindow { component.window }
    var host: NSView { component.host }

    /// The release's gallery as the core has it: `pictures` as the release's
    /// files, or with `fromDiscogs` as Discogs' pictures, whose notice leads
    /// to `discogsPage`.
    private static func recordedGallery(
        of pictures: [BridgeReleasePicture],
        fromDiscogs: Bool,
        discogsPage: URL?
    ) -> Recorded<BridgeReleaseGallery> {
        Recorded(
            BridgeReleaseGallery.oneGroup(
                fromDiscogs ? .catalog(sourceName: "Discogs") : .releaseFiles,
                pictures,
                discogsPage: discogsPage
            )
        )
    }

    /// Hosts the sheet over `pictures`, opened on the lightbox at the picture
    /// `focus` names when there is one, and runs `body` once it has settled.
    /// With `discogsPage`, the pictures are Discogs', and their notice opens
    /// that page; `fromDiscogs` makes them Discogs' with no page. The answers of the calls and reads named `holding` wait for
    /// the test to hand them on.
    static func open(
        _ pictures: [BridgeReleasePicture],
        opensOn focus: BridgeCoverKey? = nil,
        discogsPage: URL? = nil,
        fromDiscogs: Bool = false,
        holding: [String] = [],
        _ body: (HostedCoverSheet) async throws -> Void
    ) async throws {
        let answers = Self.answers(holding: holding)
        let gallery = recordedGallery(
            of: pictures,
            fromDiscogs: fromDiscogs || discogsPage != nil,
            discogsPage: discogsPage
        )
        let openedLinks = OpenedLinks()
        let core = try fakeCore(answers, gallery: gallery)

        let editor = ReleaseEditor(
            handle: core,
            unanswered: answers.unanswered,
            bugReporter: BugReports.recording()
        )
        let images = ImageStore(handle: core, unanswered: answers.unanswered)
        let modals = ModalWindows(
            animates: false,
            bugReporter: BugReports.recording()
        )
        let uiStore = UiStore()
        let presented = Presented()
        let lightbox = LightboxImageLoad()
        try await HostedComponent.hosting(
            Presentation(presented: presented) {
                MacAlbumChangeCover(
                    owner: .release(
                        id: releaseId,
                        open: editor.releaseGallery
                    ),
                    opensOn: focus,
                    lightboxLoad: lightbox,
                    counting: answers.unanswered,
                    changeTasks: .uncounted,
                    refreshCovers: {
                        try await editor.refreshReleaseCovers(releaseId)
                    },
                    onSelect: {
                        try await editor.changeCover(releaseId, $0)
                    },
                    onDone: { presented.isShown = false }
                )
            }
            .environment(uiStore)
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .recordingOpenedLinks(in: openedLinks)
            .frame(width: size.width, height: size.height),
            size: size,
            answers: answers
        ) { component in
            try await body(
                HostedCoverSheet(
                    component: component,
                    core: core,
                    modals: modals,
                    uiStore: uiStore,
                    gallery: gallery,
                    openedLinks: openedLinks
                )
            )
        }
    }

    /// Owed answers that hold those of the calls and reads named `names`.
    private static func answers(holding names: [String]) -> OwedAnswers {
        let answers = OwedAnswers()
        for name in names { answers.hold(call: name) }
        return answers
    }

    /// The core the sheet runs on: it reads the pictures of `gallery`, and
    /// takes the release's lookup of catalog pictures and its cover.
    private static func fakeCore(
        _ answers: OwedAnswers,
        gallery: Recorded<BridgeReleaseGallery>
    ) throws -> FakeAppHandle {
        let core = FakeAppHandle(
            line: answers,
            albumRows: [],
            gallery: { gallery.value.shown(focus: $0.focus) },
            pictureBytes: BoardArtwork.gradient(named: "Cover sheet fixture")
        )
        core.seedReleaseCoverRefresh(releaseId: releaseId)
        try #require(core.albumArea)
            .seedReleaseMedia(releaseId: releaseId, documents: [:]) { _ in }
        return core
    }

    /// The release's image file `name`, which is its saved cover when
    /// `isCover`.
    static func file(_ name: String, isCover: Bool = false)
        -> BridgeReleasePicture
    {
        .releaseFile(
            id: name,
            name: name,
            releaseId: releaseId,
            isCover: isCover
        )
    }

    /// The front cover that Discogs offers, which is the release's saved
    /// cover.
    static let discogsCover: BridgeReleasePicture = {
        let image = BridgeRemoteImageSet(
            url: "https://i.discogs.com/front.jpg",
            downscaled: []
        )
        return BridgeReleasePicture(
            key: .remote(url: image.url),
            image: .remote(image: image),
            name: .catalog(label: .gallery(types: [.front], comment: "")),
            choice: .cover
        )
    }()

    /// The release's pictures become `pictures`, which the sheet's read
    /// answers.
    func change(to pictures: [BridgeReleasePicture]) throws {
        gallery.change { $0 = .oneGroup(.releaseFiles, pictures) }
        try #require(core.albumArea).galleryChanged()
    }

    /// How many times the sheet asked its read for a picture.
    var galleryRequests: Int {
        answers.calls.all.count { $0.name == "releaseGallery.setRelease" }
    }

    /// The covers the sheet saved.
    var saves: Int {
        answers.calls.all.count { $0.name == "changeCover" }
    }

    /// Whether the sheet asked core for the bytes of the picture `name`.
    func asksFor(_ name: String) -> Bool {
        answers.calls.all.contains {
            $0.name == "fetchReleaseImageBytes" && $0.arguments.contains(name)
        }
    }

    /// Whether the sheet shows the text `words`.
    func shows(_ words: String) throws -> Bool {
        try component.elements().contains { $0.textWords == words }
    }

    /// The tile of the picture `name`, whose name adds *Cover* on the saved
    /// cover's.
    func tile(_ name: String) throws -> AccessibilityTree.Node {
        try #require(
            try component.elements()
                .first {
                    $0.role == NSAccessibility.Role.button.rawValue
                        && $0.names.contains {
                            $0 == name || $0.hasPrefix("\(name),")
                        }
                },
            "no tile of \(name)"
        )
    }

    func click(tile name: String, count: Int = 1) throws {
        try HostedInput.click(
            at: try tile(name).center(in: window),
            in: window,
            count: count
        )
    }

    /// The elements of the lightbox `panel`.
    func elements(of panel: NSPanel) throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.read(of: panel, subject: "the lightbox").nodes
    }
}

/// Whether the sheet is presented.
@MainActor
@Observable
private final class Presented {
    var isShown = true
}

/// Draws the sheet while it is presented, as the presenter of the app's sheets
/// does.
private struct Presentation<Sheet: View>: View {
    let presented: Presented
    @ViewBuilder
    let sheet: () -> Sheet

    var body: some View {
        if presented.isShown { sheet() }
    }
}
