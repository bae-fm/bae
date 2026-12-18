import BaeKit
import SwiftUI

/// The template image of a site's mark from the asset catalog's `SiteMarks`,
/// which both apps bundle, scaled to fit the frame its caller gives it. Each
/// app draws the kinds that have no image there itself.
public struct SiteMarkImage: View {
    @CountsBody(SiteMarkImage.self)
    private var countsBody

    private let kind: SiteMarkKind

    public init(_ kind: SiteMarkKind) {
        self.kind = kind
    }

    public var body: some View {
        Image("SiteMarks/\(kind.rawValue)")
            .resizable()
            .renderingMode(.template)
            .scaledToFit()
            .countsLayout(countsBody)
    }
}
