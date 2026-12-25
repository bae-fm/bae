import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The text of a sheet's parts in a right-to-left window, under a parent that
/// centers its own text.
@MainActor
@Suite("Sheet text direction")
struct SheetDirectionTests {
    /// Too long for one line of any view here.
    private static let paragraph =
        "אבג דהו זחט יכל מנס עפצ קרש תאב גדה וזח אבג דהו זחט יכל מנס עפצ קרש תאב גדה וזח"

    @Test(
        "a header's title starts at the right under a parent that centers text"
    )
    func aModalHeaderInACenteredParentStartsItsTitleAtTheRightInHebrew()
        async throws
    {
        try await startsItsTextAtTheRight(
            MacModalHeader(verbatim: Self.paragraph) { EmptyView() }
                .frame(width: 300)
        )
    }

    @Test("a sheet's text starts at the right under a parent that centers text")
    func aSheetInACenteredParentStartsItsTextAtTheRightInHebrew()
        async throws
    {
        try await startsItsTextAtTheRight(
            MacSheet(verbatim: Self.paragraph, width: 300) {
                Text(verbatim: Self.paragraph)
            } footer: {
                EmptyView()
            }
        )
    }

    @Test("an edit form's text starts at the right under a centering parent")
    func anEditFormInACenteredParentStartsItsTextAtTheRightInHebrew()
        async throws
    {
        try await startsItsTextAtTheRight(
            MacEditForm {
                Text(verbatim: Self.paragraph)
            }
            .frame(width: 300)
        )
    }

    /// Checks that `view` draws the same under a parent that centers its text
    /// as under one that starts it, which in Hebrew is at the right.
    private func startsItsTextAtTheRight(_ view: some View) async throws {
        let size = NSSize(width: 400, height: 260)
        func picture(_ alignment: TextAlignment) async throws -> HostedPicture {
            try await SnapshotTestSupport.picture(
                of:
                    view
                    .frame(width: size.width, height: size.height)
                    .multilineTextAlignment(alignment)
                    .environment(\.layoutDirection, .rightToLeft),
                size: size
            )
        }
        #expect(try await picture(.center) == picture(.leading))
    }
}
