import BaeKit
import BaeKitViews
import SwiftUI

/// A sketch of the open album's head with no cover, for the Detail setting in
/// Appearance: the title and artist as bars, the release's edition and copy
/// lines in words when `level` is More, then Play, Details and ⋯ as plain
/// shapes. It is the board's sketch: the head drawn at its own size, then
/// shrunk into a box of 112 by 52 points.
public struct MacAlbumSketch: View {
    @CountsBody(MacAlbumSketch.self)
    private var countsBody

    let level: BridgeAlbumHeadDetail

    public init(
        level: BridgeAlbumHeadDetail
    ) {
        self.level = level
    }

    @Environment(\.accentChoice)
    private var accent
    @Environment(BugReports.self)
    private var bugReports

    /// The scale the head's own size shrinks by.
    private static let zoom: CGFloat = 0.44
    private static let width: CGFloat = 112
    private static let height: CGFloat = 52

    /// The sample lines are formed as a release's are, so they read in the
    /// person's language.
    private var editionLine: String {
        PressingText.line(
            bridgeEditionTerms(
                year: nil,
                labels: [
                    BridgeEditionLabel(
                        name: "Harbor Records",
                        catalogNumbers: ["HR-1042"]
                    )
                ],
                area: .country(code: "US")
            ),
            reportingTo: bugReports
        )
    }
    private var copyLine: String {
        PressingText.copyLine(
            media: [.worded(label: bridgeMediumLabel(medium: .cd))],
            details: [],
            length: .minutesOnly(minutes: 52),
            reportingTo: bugReports
        )
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            bar(width: 104, height: 14, fill: Theme.textPrimary)
            bar(width: 68, height: 7, fill: Theme.textSecondary)
            if level == .more {
                VStack(alignment: .leading, spacing: 0) {
                    Text(verbatim: editionLine)
                    Text(verbatim: copyLine)
                }
                .themeText(.detail)
                .foregroundStyle(Theme.textTertiary)
                .lineLimit(1)
                .fixedSize()
            }
            HStack(spacing: ThemeSpace.inline) {
                shape(width: 38, fill: accent.buttonColor)
                shape(width: 38, fill: Theme.tile)
                shape(width: 18, fill: Theme.tile)
            }
            .padding(.top, ThemeSpace.inline)
        }
        .padding(.horizontal, ThemeSpace.edge)
        .frame(width: Self.width / Self.zoom, alignment: .leading)
        .scaleEffect(Self.zoom)
        .frame(width: Self.width, height: Self.height)
        .background(
            Theme.background,
            in: RoundedRectangle(cornerRadius: ThemeRadius.control)
        )
        .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.control))
        .accessibilityHidden(true)
        .countsLayout(countsBody)
    }

    private func bar(width: CGFloat, height: CGFloat, fill: some ShapeStyle)
        -> some View
    {
        RoundedRectangle(cornerRadius: ThemeRadius.bar)
            .fill(fill)
            .frame(width: width, height: height)
    }

    private func shape(width: CGFloat, fill: some ShapeStyle) -> some View {
        RoundedRectangle(cornerRadius: ThemeRadius.chip)
            .fill(fill)
            .frame(width: width, height: 18)
    }
}
