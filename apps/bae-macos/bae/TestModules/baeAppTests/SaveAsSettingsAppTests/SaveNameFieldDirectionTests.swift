import AppKit
import BaeKit
import Combine
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Where a name pattern's chips are in the right-to-left layout of the Arabic
/// and Hebrew translations.
@Suite("SaveNameField direction")
@MainActor
struct SaveNameFieldDirectionTests {
    private static let width: CGFloat = 400
    /// How far a chip's margin can keep the caret from the field's edge.
    private static let chipMargin: CGFloat = 8

    @Test
    func theFirstChipIsAtTheRight() async throws {
        let pattern: [BridgeSaveFilenamePiece] = [
            .value(value: .artist), .text(text: " - "), .value(value: .album),
        ]
        try await withField(pattern) { _, field in
            let fromLeft = try [4, 3, 2, 1, 0]
                .map {
                    try field.characterBox(at: $0)
                }
            let starts = fromLeft.map(\.minX)
            #expect(starts == starts.sorted(), "\(starts)")
            #expect(
                Self.width - fromLeft[4].maxX < Self.chipMargin,
                "\(fromLeft)"
            )
        }
    }

    @Test
    func chipsWrapFromTheRight() async throws {
        let pattern: [BridgeSaveFilenamePiece] = Array(
            repeating: [.value(value: .artist), .text(text: " - ")],
            count: 12
        )
        .flatMap { $0 }
        try await withField(pattern) { _, field in
            // Each line's top and the right edge of its rightmost character.
            var lines: [(top: CGFloat, right: CGFloat)] = []
            for offset in 0..<field.storage.length {
                let box = try field.characterBox(at: offset)
                if lines.last?.top == box.minY {
                    lines[lines.count - 1].right = max(
                        lines[lines.count - 1].right,
                        box.maxX
                    )
                }
                else {
                    lines.append((box.minY, box.maxX))
                }
            }
            #expect(lines.count > 1, "\(lines)")
            #expect(
                lines.allSatisfy { Self.width - $0.right < Self.chipMargin },
                "\(lines)"
            )
        }
    }

    /// Hosts the field with `pattern`, focused, in a right-to-left layout.
    private func withField(
        _ pattern: [BridgeSaveFilenamePiece],
        _ body: (NSWindow, SaveNameFieldView) async throws -> Void
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            SaveNameField(
                pieces: pattern,
                adds: Empty().eraseToAnyPublisher(),
                focused: .constant(false),
                setPieces: { _ in },
                fail: { _ in }
            )
            .frame(width: Self.width)
            .environment(\.layoutDirection, .rightToLeft),
            size: NSSize(width: Self.width, height: 200)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let field = try #require(
                host.firstDescendant(ofType: SaveNameFieldView.self)
            )
            #expect(window.makeFirstResponder(field))
            try await SnapshotTestSupport.settle(host)
            try await body(window, field)
        }
    }
}
