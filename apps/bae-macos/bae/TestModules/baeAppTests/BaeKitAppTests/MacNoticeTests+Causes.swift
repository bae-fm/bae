import AppKit
import ApplicationServices
import BaeKit
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The panel of an error's causes, which the alert of a notice's Details
/// shows.
extension MacNoticeTests {
    @Test("Copy details is at the left of the causes in Hebrew")
    func theCopyButtonIsAtTheLeftOfAnErrorsDetailsInHebrew() async throws {
        let (words, copy) = try await Self.causesAndCopy(.rightToLeft)
        #expect(abs(copy.x - ThemeSpace.related) <= 0.5, "\(copy)")
        for causes in words {
            #expect(causes.x >= copy.x + copy.width, "\(causes) \(copy)")
            let inset = Self.causesWidth - causes.x - causes.width
            #expect(
                abs(inset - ThemeSpace.related - ThemeSpace.line) <= 0.5,
                "\(causes)"
            )
        }
    }

    @Test("Copy details is at the right of the causes in English")
    func theCopyButtonIsAtTheRightOfAnErrorsDetailsInEnglish() async throws {
        let (words, copy) = try await Self.causesAndCopy(.leftToRight)
        let edge = Self.causesWidth - copy.x - copy.width
        #expect(abs(edge - ThemeSpace.related) <= 0.5, "\(copy)")
        for causes in words {
            #expect(causes.x + causes.width <= copy.x, "\(causes) \(copy)")
            #expect(
                abs(causes.x - ThemeSpace.related - ThemeSpace.line) <= 0.5,
                "\(causes)"
            )
        }
    }

    private static let causesWidth: CGFloat = 220

    /// The elements of the causes' words, which SwiftUI lists for text that
    /// can be selected, and their Copy details, in a panel `causesWidth` wide
    /// whose words are long enough to wrap beside the button.
    private static func causesAndCopy(
        _ direction: LayoutDirection
    ) async throws -> ([AccessibilityTree.Node], AccessibilityTree.Node) {
        let causes = String(repeating: "אבגד ", count: 20)
        var found: ([AccessibilityTree.Node], AccessibilityTree.Node)?
        try await HostedComponent.hosting(
            MacErrorDetails(detail: causes, excerpt: causes)
                .frame(width: causesWidth)
                .environment(\.layoutDirection, direction),
            size: NSSize(width: causesWidth, height: 160)
        ) { panel in
            let words = try panel.elements().filter { $0.textWords == causes }
            try #require(!words.isEmpty)
            found = (words, try panel.element("Copy details"))
        }
        return try #require(found)
    }

    @Test("the panel of causes starts two points under what is above it")
    func causesPanelStartsTwoPointsDown() async throws {
        let size = NSSize(width: 220, height: 160)
        try await HostedComponent.hosting(
            MacErrorDetails(
                detail: "First cause\nSecond cause",
                excerpt: "First cause\nSecond cause"
            )
            .frame(width: size.width, height: size.height, alignment: .top)
            .background(Color.white)
            .environment(\.colorScheme, .light),
            size: size
        ) { panel in
            let picture = try SnapshotTestSupport.bitmap(of: panel.host)
            let top = try #require(try picture.inkedLines().first?.top)
            let scale = CGFloat(picture.pixelsHigh) / size.height
            #expect(CGFloat(top) / scale == ThemeSpace.line)
        }
    }

    @Test("Copy details copies the causes whole, by click and by screen reader")
    func copiesTheOriginalCauses() async throws {
        let original =
            "First cause\n  Café\r\n\(String(repeating: "x", count: 500))  "
        try await HostedComponent.hosting(
            MacErrorDetails(
                detail: original,
                excerpt: "First cause\nSecond cause…"
            )
            .frame(width: 220),
            size: NSSize(width: 260, height: 160)
        ) { panel in
            NSPasteboard.general.clearContents()
            try await panel.interact(.notice(.copyCauses)) {
                try panel.click("Copy details")
            }
            #expect(Self.copied() == Data(original.utf8))

            NSPasteboard.general.clearContents()
            let buttons = try AccessibilityTree.elements(
                of: panel.window,
                roles: [kAXButtonRole],
                subject: "the panel of causes"
            )
            try #require(buttons.count == 1)
            try await panel.interact(.notice(.copyCausesByScreenReader)) {
                #expect(
                    AXUIElementPerformAction(
                        buttons[0],
                        kAXPressAction as CFString
                    ) == .success
                )
            }
            #expect(Self.copied() == Data(original.utf8))
        }
    }

    /// The bytes of the pasteboard's text.
    private static func copied() -> Data? {
        NSPasteboard.general.string(forType: .string).map { Data($0.utf8) }
    }
}
