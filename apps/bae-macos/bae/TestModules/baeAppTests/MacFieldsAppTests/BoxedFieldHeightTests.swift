import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import FormFields
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Each editable field is as tall as a Text of its type, on each hosting.
///
/// A SwiftUI `TextField` now and then takes the height of another field, also
/// one of a window that has closed, and draws its line off its place.
@MainActor
@Suite("Boxed field height")
struct BoxedFieldHeightTests {
    private static let size = NSSize(width: 600, height: 80)

    /// A field of another type hosted before each boxed field, and the other
    /// way around, many times over, since a borrowed height comes now and
    /// then.
    @Test("each field is as tall as its type, window after window")
    func eachFieldIsAsTallAsItsType() async throws {
        let body = lineHeight(of: .body)
        let detail = lineHeight(of: .detail)
        for _ in 0..<40 {
            try await expectFieldHeights(
                of: BoxedField(text: .constant("Home music")),
                [body]
            )
            try await expectFieldHeights(of: identifierBand, [detail, detail])
        }
    }

    private func lineHeight(of role: ThemeText) -> CGFloat {
        NSHostingView(
            rootView: Text(verbatim: "Ag").themeText(role).fixedSize()
        )
        .fittingSize.height
    }

    private var identifierBand: MacIdentifierBand {
        MacIdentifierBand(
            run: BridgeIdentifyRun(
                providers: [.musicBrainz],
                discId: .absent,
                barcode: .absent,
                catalog: .noneFound,
                isrc: .absent,
                search: .searched(
                    album: "Low Tide Hours",
                    artist: "Mara Quill",
                    chip: .init(look: .on, trailing: .nothing)
                ),
                foundKinds: [],
                readingArtwork: false,
                artworkImage: nil
            ),
            onToggleLookup: { _ in },
            onRetryFailed: {},
            onEditTitleSearch: { _, _ in },
            listsCatalogCandidates: .constant(false)
        )
    }

    /// Hosts `view` in a window of its own and expects its editable fields to
    /// be `heights` tall.
    private func expectFieldHeights(
        of view: some View,
        _ heights: [CGFloat]
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            view.frame(
                width: Self.size.width,
                height: Self.size.height,
                alignment: .topLeading
            ),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            #expect(fields.map(\.frame.height) == heights)
        }
    }
}
