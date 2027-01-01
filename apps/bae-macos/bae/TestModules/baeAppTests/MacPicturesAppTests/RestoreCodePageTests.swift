import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// The printed restore code, in the reader's language and direction.
@MainActor
@Suite("Restore code page")
struct RestoreCodePageTests {
    private static let code = "ABCD EFGH"

    /// 2026-03-03T12:00:00Z.
    private static let date = Date(timeIntervalSince1970: 1_772_539_200)

    @Test("the page has its title and date in German, and no name or key")
    func restorePageOmitsLibraryAndKeys() async throws {
        let lines = try await Self.lines(
            locale: Locale(identifier: "de_DE"),
            direction: .leftToRight
        )

        #expect(
            lines.map(\.words).prefix(3) == [
                "bae-Wiederherstellungscode",
                "Dropbox",
                "Gedruckt am 3. März 2026",
            ]
        )
        // The title, the two lines under it, the code and how to use it.
        #expect(lines.count == 5)
        #expect(try #require(lines.first).left < 68)
    }

    @Test("in Arabic, the page's text starts at the right")
    func restorePageReadsRightToLeft() async throws {
        let lines = try await Self.lines(
            locale: Locale(identifier: "ar"),
            direction: .rightToLeft
        )

        let title = try #require(lines.first)
        #expect(title.left > 300 && title.right > 544)
    }

    @Test("a library on a computer has the computer's name, and no way back")
    func restorePageOfAKeptLibrarySaysWhatTheCodeCannotDo() async throws {
        let lines = try await Self.lines(
            location: .ownComputer(computer: "Ana’s Mac"),
            locale: Locale(identifier: "en_US"),
            direction: .leftToRight
        )

        let words = lines.map(\.words)
        #expect(words.contains("Ana’s Mac"), "\(words)")
        let instructions = try #require(words.last)
        #expect(
            instructions.contains(
                "It cannot bring the library back if you lose that computer."
            ),
            "\(instructions)"
        )
        #expect(!instructions.contains("cloud"), "\(instructions)")
    }

    /// One line of the page's text, and its sides in the page's points.
    private struct Line {
        let words: String
        let left: Double
        let right: Double
    }

    private static func lines(
        location: BridgeStorageLocation = .dropbox(
            location: .appFolder,
            accountLabel: nil,
            folderLabel: nil
        ),
        locale: Locale,
        direction: LayoutDirection
    ) async throws -> [Line] {
        let page = RestoreCodePage(
            code: code,
            location: location,
            date: date
        )
        .environment(\.locale, locale)
        .environment(\.layoutDirection, direction)
        return try await SnapshotTestSupport.withHostedWindow(
            page,
            size: RestoreCodePage.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "Restore code page"
            )
            return tree.nodes.compactMap { node in
                node.textWords.map {
                    Line(
                        words: $0,
                        left: Double(node.x),
                        right: Double(node.x + node.width)
                    )
                }
            }
        }
    }
}
