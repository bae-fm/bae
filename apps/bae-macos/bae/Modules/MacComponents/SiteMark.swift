import BaeKit
import BaeKitViews
import SwiftUI

/// The sites that have a mark of their own, and `website`, the globe, which
/// a site at any other address draws. MusicBrainz draws the globe too: its
/// logo is a music note, and bae draws none.
public enum SiteMarkKind: String, CaseIterable, Sendable {
    case wikipedia
    case wikidata
    case discogs
    case allmusic
    case applemusic
    case bandcamp
    case deezer
    case facebook
    case genius
    case instagram
    case musiksammler
    case rateyourmusic
    case soundcloud
    case spotify
    case youtube
    case website

    public init(catalog: BridgeCatalog) {
        switch catalog {
        case .musicBrainz: self = .website
        case .discogs: self = .discogs
        case .allMusic: self = .allmusic
        case .appleMusic: self = .applemusic
        case .bandcamp: self = .bandcamp
        case .deezer: self = .deezer
        case .genius: self = .genius
        case .musikSammler: self = .musiksammler
        case .rateYourMusic: self = .rateyourmusic
        case .spotify: self = .spotify
        case .wikidata: self = .wikidata
        }
    }

    public init(site: BridgeLinkSite) {
        switch site {
        case .wikipedia: self = .wikipedia
        case .wikidata: self = .wikidata
        case .discogs: self = .discogs
        case .musicBrainz: self = .website
        case .allMusic: self = .allmusic
        case .bandcamp: self = .bandcamp
        case .youTube: self = .youtube
        case .instagram: self = .instagram
        case .soundCloud: self = .soundcloud
        case .facebook: self = .facebook
        case .website: self = .website
        }
    }
}

/// The mark of a site a link goes to, in the secondary text colour,
/// 14 points across. Every mark is scaled and centred to the same visual size
/// in a 16 by 16 grid. Each is a template image of the asset catalog's
/// `SiteMarks`, except Rate Your Music's, whose stripes cut through its disc,
/// and a website's, the system globe.
struct SiteMark: View {
    @CountsBody(SiteMark.self)
    private var countsBody

    let kind: SiteMarkKind
    private static let size: CGFloat = 14

    var body: some View {
        mark
            .frame(width: Self.size, height: Self.size)
            .foregroundStyle(Theme.textSecondary)
            .accessibilityHidden(true)
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var mark: some View {
        switch kind {
        case .rateyourmusic:
            RateYourMusicMark()
        case .website:
            // The margin the other marks have in their 16 by 16 grid.
            Image(systemName: "globe")
                .resizable()
                .scaledToFit()
                .padding(Self.size / 16)
        default:
            Image("SiteMarks/\(kind.rawValue)")
                .resizable()
                .renderingMode(.template)
                .scaledToFit()
        }
    }
}

/// Rate Your Music's disc with two stripes and a dot cut out of it, drawn in a
/// 24 by 24 grid that sits scaled in the mark's 16 by 16 one.
private struct RateYourMusicMark: View {
    @CountsBody(RateYourMusicMark.self)
    private var countsBody

    var body: some View {
        Canvas { context, size in
            let unit = size.width / 16 * 0.6364
            let origin = size.width / 16 * 0.364
            func point(_ x: CGFloat, _ y: CGFloat) -> CGPoint {
                CGPoint(x: origin + x * unit, y: origin + y * unit)
            }
            context.fill(
                Path(
                    ellipseIn: CGRect(
                        origin: point(1, 1),
                        size: CGSize(width: 22 * unit, height: 22 * unit)
                    )
                ),
                with: .foreground
            )
            var stripes = Path()
            stripes.move(to: point(0.5, 10))
            stripes.addCurve(
                to: point(12, 8.5),
                control1: point(5, 6.5),
                control2: point(9, 9.5)
            )
            stripes.addCurve(
                to: point(23.5, 6.5),
                control1: point(15, 7.5),
                control2: point(18, 4.5)
            )
            stripes.move(to: point(0.5, 15.5))
            stripes.addCurve(
                to: point(14, 13),
                control1: point(6, 11.5),
                control2: point(10, 14.5)
            )
            stripes.addCurve(
                to: point(23.5, 12),
                control1: point(18, 11.5),
                control2: point(19.5, 10)
            )
            context.blendMode = .clear
            context.stroke(stripes, with: .foreground, lineWidth: 1.6 * unit)
            context.fill(
                Path(
                    ellipseIn: CGRect(
                        origin: point(14.5, 14),
                        size: CGSize(width: 4 * unit, height: 4 * unit)
                    )
                ),
                with: .foreground
            )
        }
        .countsLayout(countsBody)
    }
}
