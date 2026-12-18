import BaeKit
import BaeKitViews
import SwiftUI

/// The mark of the site a person's link goes to, drawn in the secondary text
/// colour, 18 points across: a template image of the asset catalog's
/// `SiteMarks`, which both apps bundle. A website, MusicBrainz among them,
/// draws a globe, since MusicBrainz's logo is a music note.
struct SiteMark: View {
    @CountsBody(SiteMark.self)
    private var countsBody

    private let kind: SiteMarkKind

    /// The side of the mark.
    private static var side: CGFloat { 18 }

    init(_ site: BridgeLinkSite) {
        kind = SiteMarkKind(site: site)
    }

    var body: some View {
        mark
            .frame(width: Self.side, height: Self.side)
            .foregroundStyle(Theme.textSecondary)
            .accessibilityHidden(true)
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var mark: some View {
        if kind == .website {
            GlobeMark()
        }
        else {
            Image("SiteMarks/\(kind.rawValue)")
                .resizable()
                .renderingMode(.template)
                .scaledToFit()
        }
    }
}

/// A globe, drawn on a 16-point grid scaled to the mark's side.
private struct GlobeMark: View {
    @CountsBody(GlobeMark.self)
    private var countsBody

    var body: some View {
        Canvas { context, canvas in
            let unit = canvas.width / 16
            context.scaleBy(x: unit, y: unit)
            context.stroke(
                Path(ellipseIn: CGRect(x: 2, y: 2, width: 12, height: 12)),
                with: .foreground,
                lineWidth: 1.3
            )
            var lines = Path()
            lines.move(to: CGPoint(x: 2, y: 8))
            lines.addLine(to: CGPoint(x: 14, y: 8))
            for bulge: CGFloat in [-2.2, 2.2] {
                lines.move(to: CGPoint(x: 8, y: 2))
                lines.addCurve(
                    to: CGPoint(x: 8, y: 14),
                    control1: CGPoint(x: 8 + bulge, y: 4),
                    control2: CGPoint(x: 8 + bulge, y: 12)
                )
            }
            context.stroke(lines, with: .foreground, lineWidth: 1.1)
        }
        .countsLayout(countsBody)
    }
}
