import AppKit
import BaeKit
import BaeKitStore
import SwiftUI
import Testing

@testable import FormFields
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// An inline field is as tall as a Text of its font inside the field's
/// padding, on every hosting.
///
/// The text field behind it clips to its own bounds, and a SwiftUI
/// `TextField` now and then handed it the height of another field in the
/// same tree, cutting the top off a title. The field lays itself out from a
/// Text of the same font, pads it as its chrome does and edits in exactly
/// that frame, so its height is that box's on the first hosting, on a
/// remount, and everywhere in between.
@MainActor
@Suite("Inline field height")
struct InlineFieldHeightTests {
    private static let size = NSSize(width: 900, height: 500)
    private static let titleFont = Font.system(size: 22, weight: .semibold)

    @MainActor
    private final class Measured {
        var textHeight: CGFloat?
    }

    /// The box of an inline field holding a line `textHeight` tall.
    private static func boxHeight(_ textHeight: CGFloat) -> CGFloat {
        max(
            FieldChrome.inlineMinHeight,
            textHeight + 2 * FieldChrome.padding(of: .inline).height
        )
    }

    /// The header's title field, hosted twice in one process with a remount
    /// between, is exactly as tall as the box of a Text of the title's font
    /// each time.
    @Test("the title field takes its height from its text, remount or not")
    func theTitleFieldTakesItsHeightFromItsText() async throws {
        let release = try await OpenedRelease.open()
        defer { release.session.cancelTasks() }
        let first = try await hostedTitleFieldHeight(of: release)
        let second = try await hostedTitleFieldHeight(of: release)

        let measured = Measured()
        try await SnapshotTestSupport.withHostedWindow(
            Text(verbatim: release.title)
                .font(Self.titleFont)
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.height
                } action: {
                    measured.textHeight = $0
                }
                .frame(
                    width: Self.size.width,
                    height: Self.size.height,
                    alignment: .topLeading
                ),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let boxHeight = Self.boxHeight(
                try #require(measured.textHeight)
            )
            #expect(first == boxHeight)
            #expect(second == boxHeight)
        }
    }

    /// Every field in the header is exactly as tall as the box of a line of
    /// the field's own font, on every one of many hostings. The
    /// borrowed height came a few hostings in a thousand, so the check is
    /// made of many hostings rather than one.
    @Test("every field is as tall as its own font, hosting after hosting")
    func everyFieldIsAsTallAsItsOwnFont() async throws {
        // Title, album year and year, a field per barcode row, and a name
        // and a catalog number per label row.
        let release = try await OpenedRelease.open()
        defer { release.session.cancelTasks() }
        let pressing = release.session.values.pressing
        let expectedFields =
            3 + pressing.barcodes.count + 2 * pressing.labels.count
        for _ in 0..<40 {
            try await withHostedHeader(of: release) { _, host in
                try await SnapshotTestSupport.settle(host)
                let fields = SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .filter(\.isEditable)
                #expect(fields.count == expectedFields)
                for field in fields {
                    #expect(
                        field.frame.height
                            == Self.boxHeight(
                                field.intrinsicContentSize.height
                            ),
                        "\(field.font?.pointSize ?? 0)-point field is \(field.frame.height) tall"
                    )
                }
            }
        }
    }

    /// One hosting of the header: the height of the title's text field as
    /// AppKit laid it out.
    private func hostedTitleFieldHeight(
        of release: OpenedRelease
    ) async throws -> CGFloat {
        return try await withHostedHeader(of: release) { _, host in
            try await SnapshotTestSupport.settle(host)
            let titleField = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .first { $0.stringValue == release.title }
            )
            return titleField.frame.height
        }
    }

    /// The release header over the library's first release, hosted in the
    /// app's own environment.
    private func withHostedHeader<Value>(
        of release: OpenedRelease,
        _ body: (NSWindow, NSView) async throws -> Value
    ) async throws -> Value {
        let session = release.session
        return try await AppHostedWindow.with(
            ReleaseMetadataHeader(
                values: session.values,
                pressingOffers: session.facts.pressingOffers,
                albumPeople: session.albumArtists,
                writer: session.fieldWriter,
                editingCommands: session.editingCommands,
                artistSearch: { _ in .fixed([], answers: UnansweredCount()) },
                cover: { EmptyView() },
                audioFacts: { EmptyView() },
                albumRow: { EmptyView() }
            )
            .preferredColorScheme(.light)
            .background(.white)
            .frame(width: Self.size.width, height: Self.size.height),
            in: .stores,
            size: Self.size
        ) {
            try await body($0, $1)
        }
    }
}

/// The library's first release, opened for editing through the app's own
/// release editor: the session and the parts core read for it.
@MainActor
private struct OpenedRelease {
    let session: ReleaseMetadataEditSession

    var title: String { session.values.albumTitle }

    static func open() async throws -> OpenedRelease {
        let editor = try await AppHostedWindow.store(ReleaseEditor.self)
        let releaseId = try await AppHostedWindow.firstReleaseId()
        let session = ReleaseMetadataEditSession(
            releaseId: releaseId,
            opened: try await editor.openReleaseEdit(releaseId),
            commands: editor.editCommands()
        )
        try await Wait.until("the release's parts to arrive") {
            session.isLoaded
        }
        return OpenedRelease(session: session)
    }
}
