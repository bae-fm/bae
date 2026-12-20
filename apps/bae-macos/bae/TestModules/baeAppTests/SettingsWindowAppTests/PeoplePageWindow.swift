import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport

/// The Library pane of a synced library over a fake core, with the person
/// whose Mac this is, an admin, and one other person, Ben, a member: the
/// People and devices page and its subpages open from it.
@MainActor
enum PeoplePageWindow {
    /// The Library pane, before the People and devices page opens.
    static func openLibrary(
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            seed: .withStorage(.fakeS3()),
            restoreCode: .fake,
            prepare: { app in
                app.handle.fakeSettings.deliverPeople(
                    PreviewData.members(reaching: PreviewData.previewStorage)
                )
                app.handle.fakeSettings.deliverMembership(
                    BridgeMembership(members: [], selfIsAdmin: true)
                )
                app.handle.deliverSyncStatus(.fakeSynced())
            },
            body: { settings in
                try await settings.settled("People and devices to show") {
                    try settings.screen.element(
                        startingWith: "People and devices",
                        as: .button
                    )
                        != nil
                }
                try await body(settings)
            }
        )
    }

    /// The People and devices page.
    static func open(
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await openLibrary { settings in
            try settings.click(
                #require(
                    try settings.screen.element(
                        startingWith: "People and devices",
                        as: .button
                    )
                )
            )
            try await settings.settled("the page to open") {
                try settings.nodes().contains { $0.textWords == "People" }
            }
            try await body(settings)
        }
    }

    /// Your devices, the page of the person's own devices.
    static func openDevices(
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await open { settings in
            try settings.click(
                #require(
                    try settings.screen.element(
                        startingWith: "Devices",
                        as: .button
                    )
                )
            )
            try await settings.settled("the devices to show") {
                try settings.nodes()
                    .contains { $0.controlName == "Add device…" }
            }
            try await body(settings)
        }
    }

    /// Ben's page, which an admin opens from the people.
    static func openBen(
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await open { settings in
            try settings.click(
                #require(
                    try settings.screen.element(
                        startingWith: "Ben",
                        as: .button
                    )
                )
            )
            try await settings.settled("Ben's page to open") {
                try settings.nodes().contains { $0.controlName == "Make admin" }
            }
            try await body(settings)
        }
    }
}
