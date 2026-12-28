import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The lightbox over the Change cover sheet of a release, as the release's
/// pictures and the sheet's saves change under it.
extension CoverLightboxTests {
    @Test(
        "With no picture in the sheet, Space opens no lightbox",
        AppHost.foreground
    )
    func aGalleryWithoutPicturesOpensNoLightbox() async throws {
        try await HostedCoverSheet.open([
            HostedCoverSheet.file("front.png", isCover: true)
        ]) { sheet in
            try sheet.change(to: [])
            try await sheet.component.settle()

            try await sheet.component.interact(
                .coverSheet(.pressSpaceWithoutPictures),
                callNames: []
            ) {
                try HostedInput.keyEquivalent(.space, in: sheet.host)
            }
            #expect(sheet.modals.panels.isEmpty)
        }
    }

    @Test(
        "A picture that leaves with its lightbox open leaves No cover art available with Done",
        AppHost.foreground
    )
    func aPictureThatLeavesWhileItsLightboxIsOpen() async throws {
        try await HostedCoverSheet.open([
            HostedCoverSheet.file("front.png", isCover: true)
        ]) { sheet in
            let panel = try await openWithSpace(sheet)
            try sheet.change(to: [])
            try await sheet.component.settle()
            let empty = try sheet.elements(of: panel)
            #expect(empty.contains { $0.textWords == "No cover art available" })

            let done = try #require(
                empty.first { $0.controlName == "Done" }
            )
            try await sheet.component.interact(
                .coverSheet(.closeEmptiedLightbox),
                callNames: []
            ) {
                try HostedInput.click(
                    at: done.center(in: panel),
                    in: panel,
                    count: 1
                )
            }
            #expect(sheet.modals.panels.isEmpty)
            #expect(sheet.saves == 0)
        }
    }

    @Test(
        "A picture that comes back in the open lightbox takes the keyboard, and Escape closes it",
        AppHost.foreground
    )
    func aPictureThatReturnsTakesTheKeysBack() async throws {
        let front = HostedCoverSheet.file("front.png", isCover: true)
        try await HostedCoverSheet.open([front]) { sheet in
            let panel = try await openWithSpace(sheet)
            try sheet.change(to: [])
            try await sheet.component.settle()
            try sheet.change(to: [front])
            try await sheet.component.settle()
            #expect(
                try !sheet.elements(of: panel)
                    .contains { $0.textWords == "No cover art available" }
            )
            try await LayerPanels.focused(panel)

            try await sheet.component.interact(
                .coverSheet(.closeReturnedLightbox),
                callNames: []
            ) {
                try HostedInput.keyDown(.escape, in: panel)
            }
            #expect(sheet.modals.panels.isEmpty)
        }
    }

    @Test(
        "A double click on a tile opens nothing while a cover saves",
        AppHost.foreground
    )
    func aTileThatIsOffOpensNoLightbox() async throws {
        try await HostedCoverSheet.open(
            [
                HostedCoverSheet.file("front.png"),
                HostedCoverSheet.file("booklet.png"),
            ],
            holding: ["changeCover"]
        ) { sheet in
            try HostedInput.keyEquivalent(.return, in: sheet.host)
            try await sheet.component.settle()
            #expect(try sheet.shows("Saving the cover…"))

            try await sheet.component.interact(
                .coverSheet(.doubleClickTileThatIsOff),
                callNames: []
            ) {
                try sheet.click(tile: "booklet.png")
                try sheet.click(tile: "booklet.png", count: 2)
            }
            #expect(sheet.modals.panels.isEmpty)
            #expect(sheet.answers.handOnHeld(call: "changeCover"))
            try await sheet.component.settle()
        }
    }

    @Test(
        "A sheet asked to open on a picture shows it in the lightbox once the gallery arrives",
        AppHost.foreground
    )
    func opensOnTheLightboxOnceTheGalleryArrives() async throws {
        let booklet = HostedCoverSheet.file("booklet.png")
        try await HostedCoverSheet.open(
            [HostedCoverSheet.file("front.png", isCover: true), booklet],
            opensOn: booklet.key,
            holding: ["ReleaseGallerySubscription"]
        ) { sheet in
            #expect(sheet.modals.panels.isEmpty)

            #expect(sheet.answers.handOn(read: "ReleaseGallerySubscription"))
            try await sheet.component.settle()
            let panel = try await LayerPanels.top(sheet.modals)
            #expect(
                try sheet.elements(of: panel)
                    .contains { $0.textWords == "booklet.png" }
            )
        }
    }

    /// Opens the lightbox on the preview's picture with Space.
    private func openWithSpace(_ sheet: HostedCoverSheet) async throws
        -> NSPanel
    {
        try await sheet.component.interact(
            .coverSheet(.openLightboxWithSpace),
            callNames: ["feedPictureReadShare", "fetchReleaseImageBytes"]
        ) {
            try HostedInput.keyEquivalent(.space, in: sheet.host)
        }
        let panel = try await LayerPanels.top(sheet.modals)
        try await LayerPanels.focused(panel)
        return panel
    }
}
