import AppKit
import ApplicationServices
import BaeKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The album's menu on the album's page over a fake core, the copy of a
/// release and its storage that the person asks for from it, and the words the
/// page shows in place of Play. A test that chooses from the menu checks that
/// the panel or sheet the choice asks for opens, and each view's work against
/// its budget. Each file panel is cancelled, so nothing is written.
///
/// Spec, §2.1 and §5.3: the album's menu offers the release's own items.
@MainActor
@Suite("Copies and storage from an album's page", .serialized)
struct AlbumPageOutputTests {
    @Test("Save as… in the album's menu opens the folder panel with formats")
    func saveAsOpensTheFolderPanel() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                let asked = run.panels
                let over = try await run.overBudget(.albumDetail(.saveAlbumAs))
                {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Save as…")
                }
                let panel = asked.shown
                #expect(panel?.prompt == "Export here")
                #expect(panel?.hasAccessory == true)
                #expect(
                    run.calls("subscribeSaveChoice")
                        == ["flac"]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Export… in the album's menu opens the folder panel")
    func exportOpensTheFolderPanel() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                let asked = run.panels
                let over = try await run.overBudget(
                    .albumDetail(.exportRelease)
                ) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Export…")
                }
                let panel = asked.shown
                #expect(panel?.prompt == "Export here")
                #expect(panel?.hasAccessory == false)
                #expect(run.calls("enqueueExport").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Manage storage… opens the release's Storage sheet")
    func manageStorageOpensTheSheet() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                let over = try await run.overBudget(
                    .storageAction(.manageStorage)
                ) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Manage storage…")
                }
                let sheet = try #require(run.window.attachedSheet)
                let words = try run.layerWords(in: sheet)
                for expected in ["Storage", PageAlbum.fileName] {
                    #expect(words.contains(expected), "\(words)")
                }
                #expect(
                    run.calls("releaseFiles.setRequest").last?
                        .contains(PageAlbum.releaseId) == true
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The words in place of Play name the device that has the album")
    func restingOnTheWordsInPlaceOfPlayNamesTheDevice() async throws {
        let pages = PageAlbum.releases {
            $0.release.playability = .onOtherDevice(
                device: .active(name: "Ana’s Mac")
            )
        }
        try await PageAlbum.open(pages: pages) { run in
            #expect(try run.element(named: "Play", as: .button) == nil)
            // macOS shows an element's help in the tag under the pointer that
            // rests on it.
            let tag = try AccessibilityTree.helpTag(
                of: run.window,
                role: kAXStaticTextRole,
                saying: "Not on this device",
                subject: "the album's page"
            )
            #expect(tag == "Only on Ana’s Mac")
        }
    }

    @Test("The album's menu lists its entries in order")
    func theAlbumMenuListsItsEntriesInOrder() async throws {
        let pages = PageAlbum.releases(
            rating: .heart(hearted: false, hearters: [.member(name: "Ana")])
        )
        try await PageAlbum.open(pages: pages) { run in
            // The second release, which Set as primary release can be chosen
            // for.
            let segments = try run.elements(of: .tab).sorted { $0.x < $1.x }
            try #require(segments.count == 2)
            try run.click(centerOf: segments[1])
            try await run.settled()
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                let over = try await run.overBudget(
                    .albumDetail(.openAlbumPageMenu)
                ) {
                    try run.click(centerOf: options)
                    try await run.settled("the menu to list Shuffle") {
                        OpenMenu.titles().contains("Shuffle")
                    }
                }
                #expect(
                    OpenMenu.titles() == [
                        "Shuffle",
                        "Play next",
                        "Add to queue",
                        "Ana hearted it",
                        "Add heart",
                        "Edit…",
                        "Manage storage…",
                        "Export…",
                        "Save as…",
                        "Set as primary release",
                        "Delete release",
                        "Delete album…",
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
