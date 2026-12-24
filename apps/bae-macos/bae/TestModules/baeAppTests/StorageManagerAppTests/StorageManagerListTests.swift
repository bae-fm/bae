import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person narrows and orders the Storage manager's list. Spec §4.2: the
/// list shows every release, the local ones or the uploaded ones, the filter
/// field narrows it to the releases library search finds as each character
/// is typed, and the table sorts by each of its columns.
@MainActor
@Suite("Narrowing and sorting the Storage manager's list", .serialized)
struct StorageManagerListTests {
    @Test(
        "Typing in the filter narrows the list to the releases the text finds"
    )
    func filtersByText() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                let field = try StorageManagerFixture.filterField(in: run)
                try #require(HostedInput.focus(field, in: run.window))
                try await run.settled("the filter field to take the keys") {
                    run.isEditingText
                }
                let over = try await run.overBudget(
                    .storageManager(.filterByText),
                    settling: "the list to keep one release",
                    until: { table.numberOfRows == 1 }
                ) {
                    try run.type("04")
                }
                #expect(
                    try StorageManagerFixture.shownTitles(in: run) == [
                        "Album 04"
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cloud shows the releases in the cloud")
    func showsCloudReleases() async throws {
        try await StorageManagerFixture.open { run, table in
            let over = try await run.overBudget(
                .storageManager(.showCloudReleases),
                settling: "the list to keep the cloud's releases",
                until: { table.numberOfRows == 2 }
            ) {
                try run.press("Cloud", as: .tab)
            }
            #expect(
                try StorageManagerFixture.shownTitles(in: run) == [
                    "Album 02", "Album 03",
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Cloud over a library with nothing in the cloud says No releases")
    func saysNoReleasesInTheCloud() async throws {
        try await StorageManagerFixture.open(
            rows: [StorageManagerFixture.local]
        ) { run, table in
            let over = try await run.overBudget(
                .storageManager(.showCloudReleases),
                settling: "the list to keep no release",
                until: { table.numberOfRows == 0 }
            ) {
                try run.press("Cloud", as: .tab)
            }
            #expect(try run.lists("No releases"))
            #expect(try !run.lists("No matches"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Clicking the Size heading sorts the releases by size")
    func sortsBySize() async throws {
        try await StorageManagerFixture.open { run, table in
            let over = try await run.overBudget(
                .storageManager(.sortBySize),
                settling: "the list to sort by size",
                until: {
                    (try? StorageManagerFixture.shownTitles(in: run))
                        == ["Album 03", "Album 01", "Album 02", "Album 04"]
                }
            ) {
                try StorageManagerFixture.clickHeading("Size", of: table)
            }
            #expect(
                try StorageManagerFixture.shownTitles(in: run) == [
                    "Album 03", "Album 01", "Album 02", "Album 04",
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
