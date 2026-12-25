import Foundation

extension BridgeFactTerm {
    public func text(reportingTo bugReporter: any BridgeBugReporter) -> String {
        switch self {
        case .country(let code):
            PressingText.countryName(code, reportingTo: bugReporter)
        case .worded(let label):
            label.text
        case .counted(let count, let label):
            String.localizedStringWithFormat(
                localizedCoreString("core.pressing.media_count"),
                Int(count),
                label.text
            )
        case .year(let year):
            PressingText.year(year)
        case .labels(let labels):
            labels.map(\.text)
                .joined(
                    separator: localizedCoreString("core.label.list_separator")
                )
        }
    }
}
