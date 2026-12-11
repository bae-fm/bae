import BaeKit
import IosComponents

extension BridgeCreditsSection {
    /// The section of Details or of a track's Credits that core gave.
    var section: IosDetailsSection {
        switch self {
        case .musicians(let credits):
            IosDetailsSection(title: String(localized: "Musicians"), rows: credits.map(\.row))
        case .works(let heading, let works):
            IosDetailsSection(
                title: heading == .work ? String(localized: "Work") : String(localized: "Works"),
                rows: works.map(\.row)
            )
        case .production(let credits):
            IosDetailsSection(title: String(localized: "Production"), rows: credits.map(\.row))
        case .other(let credits):
            IosDetailsSection(title: String(localized: "Other"), rows: credits.map(\.row))
        }
    }
}
