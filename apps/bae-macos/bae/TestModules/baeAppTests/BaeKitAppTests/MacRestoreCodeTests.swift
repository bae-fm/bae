import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import CoreImage
import FakeCore
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Settings' restore code, and a code that another device scans.
@MainActor
@Suite("Mac restore code", .serialized)
struct MacRestoreCodeTests {
    private static var code: String { PreviewData.restoreCodeShare.code }

    /// The codes that Print asked to print.
    @MainActor
    private final class Printed {
        var codes: [String] = []
    }

    @Test("Copy copies the whole masked code, which no screen reader reads")
    func maskedCodeCopiesWholeWithoutBeingReadOut() async throws {
        try await Self.withRestoreCode { section, _ in
            NSPasteboard.general.clearContents()
            try await section.interact(.restoreCode(.copy)) {
                try section.click("Copy")
            }
            #expect(NSPasteboard.general.string(forType: .string) == Self.code)
            try Self.expectMasked(section)
            _ = try section.element("Copied")
        }
    }

    @Test("Copy shows no check when the code was not copied")
    func aRefusedCopyShowsNoCheck() async throws {
        var asked: [String] = []
        let refusing = CopyTextAction {
            asked.append($0)
            return false
        }
        try await Self.withRestoreCode(copyText: refusing) { section, _ in
            try await section.interact(.restoreCode(.copy)) {
                try section.click("Copy")
            }
            #expect(asked == [Self.code])
            let names = try section.elements().flatMap(\.names)
            #expect(names.contains("Copy"), "\(names)")
            #expect(!names.contains("Copied"), "\(names)")
        }
    }

    @Test("Print hands over the whole code once and leaves it masked")
    func printHandsOverTheWholeRestoreCodeOnce() async throws {
        try await Self.withRestoreCode { section, printed in
            try await section.interact(.restoreCode(.print)) {
                try section.click("Print…")
            }
            #expect(printed.codes == [Self.code])
            try Self.expectMasked(section)
        }
    }

    @Test(
        "a library on a computer says that the code is lost with the computer",
        arguments: [
            (
                String?.none,
                "It adds a new device while this Mac keeps this library. It cannot bring the library back if you lose this Mac."
            ),
            (
                "Ana’s Mac",
                "It adds a new device while Ana’s Mac keeps this library. It cannot bring the library back if you lose Ana’s Mac."
            ),
        ]
    )
    func aKeptLibrarysCodeSaysWhatItCannotDo(
        computer: String?,
        words: String
    ) async throws {
        try await Self.withRestoreCode(at: .ownComputer(computer: computer)) {
            section,
            _ in
            let read = try section.elements().flatMap(\.namesAndValueWords)
            #expect(read.contains { $0.hasSuffix(words) }, "\(read)")
        }
    }

    @Test("the QR code carries the scanned code, and Copy gives the typed one")
    func scannedAndTypedCodesStayApart() async throws {
        let typed = "4F7K-2M9Q"
        let scanned = "bae-pairing-\(typed)-with-the-storage-key"
        try await HostedComponent.hosting(
            MacScanCode(
                instruction:
                    "Scan the QR code on their device, or share the code.",
                qr: scanned,
                code: typed
            )
            .frame(width: 500),
            size: NSSize(width: 500, height: 640)
        ) { sheet in
            let picture = try #require(
                try SnapshotTestSupport.bitmap(of: sheet.host).cgImage
            )
            let detector = try #require(
                CIDetector(ofType: CIDetectorTypeQRCode, context: nil)
            )
            let decoded = detector.features(in: CIImage(cgImage: picture))
                .compactMap { ($0 as? CIQRCodeFeature)?.messageString }
            #expect(decoded == [scanned])

            NSPasteboard.general.clearContents()
            try await sheet.interact(.restoreCode(.copyScanCode)) {
                try sheet.click("Copy code")
            }
            #expect(NSPasteboard.general.string(forType: .string) == typed)
            _ = try sheet.element("Share…")
            let read = try sheet.elements()
                .flatMap { $0.names + [$0.valueWords].compactMap { $0 } }
            #expect(!read.contains { $0.contains(typed) }, "\(read)")
        }
    }

    /// The code is partly hidden, and no group of it is read out.
    private static func expectMasked(_ section: HostedComponent) throws {
        let read = try section.elements()
            .flatMap { $0.names + [$0.valueWords].compactMap { $0 } }
        #expect(read.contains("Restore code, partly hidden"), "\(read)")
        for group in code.split(separator: " ") {
            #expect(!read.contains { $0.contains(group) }, "\(group): \(read)")
        }
    }

    /// Opens Settings' restore code over a fake core that makes `code`, and
    /// gives `body` the section and what Print asked to print.
    private static func withRestoreCode(
        at location: BridgeStorageLocation = .fakeS3,
        copyText: CopyTextAction = CopyTextAction { Pasteboard.copy($0) },
        _ body: (HostedComponent, Printed) async throws -> Void
    ) async throws {
        let answers = OwedAnswers()
        let handle = FakeAppHandle(
            line: answers,
            restoreCode: PreviewData.restoreCodeShare
        )
        let reveal = RestoreCodeReveal()
        let sync = Sync(
            handle: handle,
            bugReporter: .recording()
        )
        reveal.open(sync: sync, counting: answers.unanswered)
        let printed = Printed()
        try await HostedComponent.hosting(
            Form {
                MacRestoreCode(
                    reveal: reveal,
                    location: location,
                    onPrint: { printed.codes.append($0) },
                    header: { EmptyView() }
                )
            }
            .formStyle(.settings)
            .environment(\.copyText, copyText),
            size: NSSize(width: 600, height: 200),
            answers: answers
        ) { section in
            #expect(
                answers.calls.all == [RecordedCall("generateRestoreCode")]
            )
            try await body(section, printed)
        }
    }
}
