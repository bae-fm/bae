import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import ReleaseEditing
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Import destination")
struct MacImportDestinationTests {
    @Test("A click on a destination button that is off opens no menu")
    func aDisabledDestinationOpensNoMenu() async throws {
        var chosen: [BridgeImportDestination] = []
        try await HostedComponent.hosting(
            MacImportDestination(destination: .thisDevice) {
                chosen.append($0)
            }
            .disabled(true)
            .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: NSSize(width: 300, height: 100)
        ) { component in
            try await component.interact(
                .importPane(.pressDisabledImportDestination)
            ) {
                let button = try component.element("Import to")
                #expect(!button.enabled)
                try component.click("Import to")
            }
            #expect(OpenMenu.lines() == nil)
            #expect(chosen.isEmpty)
        }
    }
}
