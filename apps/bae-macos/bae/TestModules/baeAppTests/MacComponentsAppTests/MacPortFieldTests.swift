import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The port field draws its digits each as wide as the others, as the boards
/// draw a port, whether it saves the port itself or edits its caller's text.
@MainActor
@Suite("Port field")
struct MacPortFieldTests {
    enum Commit: CaseIterable {
        case stored, draft
    }

    @Test(
        "its digits are each as wide as the others",
        arguments: Commit.allCases
    )
    func digitsAreTabular(commit: Commit) async throws {
        let size = NSSize(width: 200, height: 80)
        try await SnapshotTestSupport.withHostedWindow(
            field(commit).frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            let editor = try #require(fields.first)
            let font = try #require(editor.font)
            #expect(width("11111", in: font) == width("44444", in: font))
        }
    }

    @ViewBuilder
    private func field(_ commit: Commit) -> some View {
        switch commit {
        case .stored:
            MacPortField(value: "47777", onCommit: { _ in .stored })
        case .draft:
            MacPortField(draft: .constant("47777"))
        }
    }

    private func width(_ digits: String, in font: NSFont) -> CGFloat {
        (digits as NSString).size(withAttributes: [.font: font]).width
    }
}
