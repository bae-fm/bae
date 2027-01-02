import Foundation

extension BridgeCloudProvider {
    /// The provider's name in a storage setup list, where this Mac is one of
    /// the places.
    public var setupName: String {
        switch self {
        case .ownComputer: String(localized: "This Mac")
        case .cloudKit, .dropbox, .oneDrive, .s3, .storageService: displayName
        }
    }

    /// What a storage setup list says under the provider's name.
    public var setupSummary: String {
        switch self {
        case .cloudKit:
            String(
                localized: "Uses the Apple Account this Mac is signed in to."
            )
        case .dropbox: String(localized: "A shared folder in your Dropbox.")
        case .oneDrive: String(localized: "A folder in your OneDrive.")
        case .s3: String(localized: "S3 storage you manage.")
        case .ownComputer:
            String(
                localized:
                    "Your devices connect to this Mac, with no cloud account."
            )
        case .storageService:
            preconditionFailure("no app offers bae cloud")
        }
    }
}
