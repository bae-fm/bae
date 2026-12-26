import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.4: a copy behind another installation of its device resets at
/// once, without asking, and once the library opens again a notice names the
/// edits and files that bae did not keep.
@MainActor
@Suite("Reset of a copy that is behind", .serialized)
struct CopyResetTests {
    private static let library = BridgeLibrary.fake(
        id: "behind",
        name: "Behind library",
        isActive: true
    )

    private static let intro =
        "Another installation of this device had newer changes, so bae reset this device’s copy from the cloud."

    /// What core decides for a copy that had sent neither two edits nor one
    /// file.
    private static let unsentWork = BridgeCopyResetNotice(
        introKey: "core.sync.copy_reset.notice",
        counts: [
            BridgeCountLabel(key: "core.sync.copy_reset.edits", count: 2),
            BridgeCountLabel(key: "core.sync.copy_reset.files", count: 1),
        ]
    )

    @Test(
        "A copy that is behind resets without asking and says what it did not keep"
    )
    func aBehindCopyResetsWithoutAskingAndSaysWhatItDidNotKeep() async throws {
        try await Self.open { welcome in
            welcome.host.succeedReset(of: Self.library.id)
            try await welcome.count(.appLifecycle(.resetBehindCopy)) {
                try Self.decide(Self.unsentWork, in: welcome)
            } until: {
                welcome.app.libraryIsOpen
                    && welcome.window.attachedSheet != nil
            }
            #expect(welcome.calls("closeLibrary") == [""])
            #expect(welcome.calls("confirmDeviceReset") == [Self.library.id])
            try Self.expectNotice(in: welcome)
        }
    }

    @Test("A copy with nothing unsent resets and says nothing")
    func aBehindCopyWithNothingUnsentResetsAndSaysNothing() async throws {
        try await Self.open { welcome in
            welcome.host.succeedReset(of: Self.library.id)
            try await welcome.count(.appLifecycle(.resetBehindCopy)) {
                try Self.decide(nil, in: welcome)
            } until: {
                welcome.app.libraryIsOpen
            }
            #expect(welcome.calls("closeLibrary") == [""])
            #expect(welcome.calls("confirmDeviceReset") == [Self.library.id])
            #expect(welcome.window.attachedSheet == nil)
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("A wait for the reset decision that ends early shows nothing")
    func aCancelledWaitShowsNothing() async throws {
        try await Self.open { welcome in
            welcome.host.openedHandle.value?.fakeSync.copyResetError
                .change { $0 = .Cancelled }
            try await welcome.count(.appLifecycle(.cancelCopyResetWait)) {
                try Self.decide(nil, in: welcome)
            }
            #expect(welcome.calls("closeLibrary").isEmpty)
            #expect(welcome.calls("confirmDeviceReset").isEmpty)
            #expect(welcome.window.attachedSheet == nil)
            #expect(welcome.app.libraryIsOpen)
            #expect(try welcome.shows("No albums"))
        }
    }

    @Test("A library that closes before the decision arrives resets nothing")
    func aLibraryThatClosesFirstResetsNothing() async throws {
        try await Self.open { welcome in
            try await welcome.count(.closeLibrary) {
                // Core's decision is on its way as the person closes the
                // library.
                try Self.decide(Self.unsentWork, in: welcome)
                try MenuLookup.choose("Close Library", inMainMenu: "File")
            } until: {
                try welcome.shows("Your libraries")
            }
            #expect(welcome.calls("closeLibrary") == [""])
            #expect(welcome.calls("confirmDeviceReset").isEmpty)
            #expect(welcome.window.attachedSheet == nil)
            #expect(welcome.app.libraryIsOpen == false)
        }
    }

    @Test("Retry of a failed reset resets and says what it did not keep")
    func theRetryOfAFailedResetSaysWhatItDidNotKeep() async throws {
        try await Self.open { welcome in
            welcome.host.bootstrapError.change {
                $0 = .Diagnostic(category: .network, detail: "offline")
            }
            try await welcome.count(.appLifecycle(.failResetBehindCopy)) {
                try Self.decide(Self.unsentWork, in: welcome)
            } until: {
                try welcome.control("Retry") != nil
            }
            #expect(try welcome.shows("Could not reset from cloud"))
            // A failed reset has reset nothing, so no notice shows.
            #expect(welcome.window.attachedSheet == nil)

            welcome.host.succeedReset(of: Self.library.id)
            try await welcome.countPress(
                .appLifecycle(.retryResetBehindCopy),
                "Retry"
            ) {
                welcome.app.libraryIsOpen
                    && welcome.window.attachedSheet != nil
            }
            #expect(welcome.calls("confirmDeviceReset") == [Self.library.id])
            try Self.expectNotice(in: welcome)
        }
    }

    /// Opens the library from the welcome's list and runs `body` once the app
    /// waits for core to decide whether its copy is behind.
    private static func open(
        _ body: (baeWelcomeTestSupport.WelcomeWindow) async throws -> Void
    ) async throws {
        try await baeWelcomeTestSupport.WelcomeWindow.with(libraries: [library])
        { welcome in
            try await welcome.withKeyFocus {
                try welcome.clickLibrary(library.title)
                try await welcome.settle { welcome.app.libraryIsOpen }
                try await welcome.held("copyReset")
                try await body(welcome)
            }
        }
    }

    /// Core decides the open copy is behind, with `notice` of what it had not
    /// sent.
    private static func decide(
        _ notice: BridgeCopyResetNotice?,
        in welcome: baeWelcomeTestSupport.WelcomeWindow
    ) throws {
        let handle = try #require(welcome.host.openedHandle.value)
        handle.fakeSync.copyResetNotice.change { $0 = notice }
        try #require(welcome.host.line.handOnHeld(call: "copyReset"))
    }

    /// Expects the alert that says what a reset did not keep of `unsentWork`.
    private static func expectNotice(
        in welcome: baeWelcomeTestSupport.WelcomeWindow
    ) throws {
        let alert = try #require(welcome.window.attachedSheet)
        let words = try AccessibilityTree.layerNodes(in: alert)
            .flatMap(\.namesAndValueWords)
            .joined(separator: " ")
            .replacingOccurrences(of: "\u{00a0}", with: " ")
        for sentence in [
            intro,
            "bae did not keep 2 edits that had not synced.",
            "bae did not keep 1 file that had not uploaded.",
        ] {
            #expect(words.contains(sentence), "\(words)")
        }
    }
}
