import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("The Import tab with no folder watched")
struct MacImportEmptyStateTests {
    private static let line = "Add a folder to import music from"
    private static let keyButton = "Add Discogs key\u{2026}"

    @Test("Import folder asks for a folder")
    func importFolderAsksForAFolder() async throws {
        try await ImportListFixture.open(
            answers: ImportListFixture.unwatched,
            prepare: ImportListFixture.unwatch
        ) { run in
            #expect(try run.lists(Self.line))
            #expect(try !run.lists("Select a folder"))
            #expect(
                try run.element(named: Self.keyButton, as: .button) != nil
            )

            let over = try await run.overBudget(
                .importList(.chooseImportFolder),
                settling: "the folder picker to be asked for",
                until: { run.target.uiStore.isImportFolderPickerPresented }
            ) {
                try run.press("Import folder\u{2026}")
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A usable Discogs takes the key button away")
    func aUsableDiscogsTakesTheKeyButtonAway() async throws {
        var config = BridgeConfig.test()
        config.discogsKeyNeeded = false
        try await FakeApp.with(
            handle: ImportListFixture.handle(
                answers: ImportListFixture.unwatched,
                prepare: ImportListFixture.unwatch
            ),
            config: config
        ) { app in
            try await HarnessWindow.open(on: app) {
                ImportListFixture.window
            } _: { run in
                try #require(try run.lists(Self.line))
                try #require(
                    try run.element(named: "Import folder\u{2026}", as: .button)
                        != nil
                )
                #expect(
                    try run.element(named: Self.keyButton, as: .button) == nil
                )
            }
        }
    }
}
