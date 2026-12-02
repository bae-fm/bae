import BaeKit
import SwiftUI

extension BridgeLinkSite {
    /// The site's name, which a link shows after its mark. Names of sites
    /// are not translated; Website is the one word.
    var name: Text {
        switch self {
        case .wikipedia: Text(verbatim: "Wikipedia")
        case .website: Text("Website")
        case .bandcamp: Text(verbatim: "Bandcamp")
        case .discogs: Text(verbatim: "Discogs")
        case .musicBrainz: Text(verbatim: "MusicBrainz")
        case .youTube: Text(verbatim: "YouTube")
        case .instagram: Text(verbatim: "Instagram")
        case .soundCloud: Text(verbatim: "SoundCloud")
        case .allMusic: Text(verbatim: "AllMusic")
        case .wikidata: Text(verbatim: "Wikidata")
        case .facebook: Text(verbatim: "Facebook")
        }
    }
}

/// The mark of the site a person's link goes to, drawn in the secondary text
/// colour, 18 points across. Any site without a mark of its own draws the
/// Website's globe.
struct SiteMark: View {
    private let site: BridgeLinkSite

    /// The side of the mark.
    private static var side: CGFloat { 18 }

    init(_ site: BridgeLinkSite) {
        self.site = site
    }

    var body: some View {
        Canvas { context, canvas in
            let unit = canvas.width / 16
            var scaled = context
            scaled.scaleBy(x: unit, y: unit)
            draw(into: &scaled)
        }
        .frame(width: Self.side, height: Self.side)
        .accessibilityHidden(true)
    }

    private func draw(into context: inout GraphicsContext) {
        var ink = Ink(context: context)
        switch site {
        case .wikipedia, .allMusic, .facebook: drawLetterMark(&ink)
        case .website, .discogs, .instagram, .soundCloud, .wikidata: drawLineMark(&ink)
        case .bandcamp, .musicBrainz, .youTube: drawSolidMark(&ink)
        }
        context = ink.context
    }

    private func drawLetterMark(_ ink: inout Ink) {
        switch site {
        case .wikipedia:
            ink.letter("W", at: 8.5, font: .system(size: 12, design: .serif), knockout: false)
        case .allMusic:
            ink.fill(Ink.circle(8, 8, 6.5))
            ink.letter("A", at: 8, font: .system(size: 9, weight: .bold), knockout: true)
        default:
            ink.fill(Ink.circle(8, 8, 6.5))
            ink.letter("f", at: 8.5, font: .system(size: 10, weight: .bold), knockout: true)
        }
    }

    private func drawLineMark(_ ink: inout Ink) {
        switch site {
        case .website:
            ink.stroke(Ink.circle(8, 8, 6), 1.3)
            var globe = Path()
            globe.move(to: CGPoint(x: 2, y: 8))
            globe.addLine(to: CGPoint(x: 14, y: 8))
            for bulge: CGFloat in [-2.2, 2.2] {
                globe.move(to: CGPoint(x: 8, y: 2))
                globe.addCurve(
                    to: CGPoint(x: 8, y: 14),
                    control1: CGPoint(x: 8 + bulge, y: 4),
                    control2: CGPoint(x: 8 + bulge, y: 12)
                )
            }
            ink.stroke(globe, 1.1)
        case .discogs:
            ink.stroke(Ink.circle(8, 8, 6.5), 1.3)
            ink.stroke(Ink.circle(8, 8, 3.6), 1)
            ink.fill(Ink.circle(8, 8, 1))
        case .instagram:
            ink.stroke(
                Path(roundedRect: CGRect(x: 2, y: 2, width: 12, height: 12), cornerRadius: 3.5),
                1.4
            )
            ink.stroke(Ink.circle(8, 8, 2.8), 1.4)
            ink.fill(Ink.circle(11.6, 4.4, 0.9))
        case .soundCloud:
            var bars = Ink.lines([3], from: 12, to: 8.5)
            bars.addPath(Ink.lines([5], from: 12, to: 7))
            bars.addPath(Ink.lines([7], from: 12, to: 5.5))
            ink.stroke(bars, 1.3, round: true)
            var cloud = Path()
            cloud.move(to: CGPoint(x: 9, y: 12))
            cloud.addLine(to: CGPoint(x: 9, y: 5))
            cloud.addQuadCurve(to: CGPoint(x: 12.4, y: 7.9), control: CGPoint(x: 11.6, y: 5))
            cloud.addQuadCurve(to: CGPoint(x: 12.9, y: 12), control: CGPoint(x: 15, y: 9.5))
            cloud.closeSubpath()
            ink.stroke(cloud, 1.3, round: true)
        default:
            ink.stroke(Ink.lines([2, 4, 7, 8.5, 11, 13.5], from: 3, to: 13), 1.2)
        }
    }

    private func drawSolidMark(_ ink: inout Ink) {
        switch site {
        case .bandcamp:
            ink.fill(Ink.polygon([(1.5, 12), (5.5, 4), (14.5, 4), (10.5, 12)]))
        case .musicBrainz:
            ink.fill(Ink.polygon([(8, 1.5), (2, 5), (2, 11), (8, 14.5)]), opacity: 0.55)
            ink.fill(Ink.polygon([(8, 1.5), (14, 5), (14, 11), (8, 14.5)]))
        default:
            ink.fill(
                Path(roundedRect: CGRect(x: 1, y: 3.5, width: 14, height: 9), cornerRadius: 2.6)
            )
            ink.context.fill(
                Ink.polygon([(6.6, 5.8), (6.6, 10.2), (10.4, 8)]),
                with: .style(Theme.background)
            )
        }
    }
}

/// A site mark's drawing tools: shapes on its 16-point grid, filled or
/// stroked in the secondary text colour.
private struct Ink {
    var context: GraphicsContext
    private let colour = Theme.textSecondary

    init(context: GraphicsContext) {
        self.context = context
    }

    mutating func fill(_ path: Path, opacity: Double = 1) {
        context.fill(path, with: .style(colour.opacity(opacity)))
    }

    mutating func stroke(_ path: Path, _ width: CGFloat, round: Bool = false) {
        context.stroke(
            path,
            with: .style(colour),
            style: StrokeStyle(lineWidth: width, lineCap: round ? .round : .butt)
        )
    }

    /// `text` centred at the grid's middle and `y`, in the background's
    /// colour when it is cut out of a solid mark.
    mutating func letter(_ text: String, at y: CGFloat, font: Font, knockout: Bool) {
        let shade: AnyShapeStyle =
            knockout ? AnyShapeStyle(Theme.background) : AnyShapeStyle(colour)
        context.draw(
            Text(verbatim: text).font(font).foregroundStyle(shade),
            at: CGPoint(x: 8, y: y),
            anchor: .center
        )
    }

    static func circle(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat) -> Path {
        Path(ellipseIn: CGRect(x: x - r, y: y - r, width: 2 * r, height: 2 * r))
    }

    static func polygon(_ points: [(CGFloat, CGFloat)]) -> Path {
        var path = Path()
        path.addLines(points.map { CGPoint(x: $0.0, y: $0.1) })
        path.closeSubpath()
        return path
    }

    static func lines(_ xs: [CGFloat], from top: CGFloat, to bottom: CGFloat) -> Path {
        var path = Path()
        for x in xs {
            path.move(to: CGPoint(x: x, y: top))
            path.addLine(to: CGPoint(x: x, y: bottom))
        }
        return path
    }
}
