import Foundation

extension BridgeCloudProvider {
    /// The provider's display name. Brand names pass through verbatim
    /// (proper nouns, not translated); "S3-compatible" and "Kept on a
    /// computer" resolve the catalog keys the core owns. The core chooses the provider;
    /// this is the UI's locale rendering of it.
    public var displayName: String {
        switch self {
        case .cloudKit: return "iCloud"
        case .dropbox: return "Dropbox"
        case .oneDrive: return "OneDrive"
        case .storageService: return "bae cloud"
        case .s3, .ownComputer:
            return localizedCloudProviderName(provider: self)
        // A provider Rust added that this Swift hasn't mapped yet: show the raw
        // case so it reads as visibly unhandled rather than rendering blank.
        @unknown default: return "\(self)"
        }
    }
}

extension BridgeStorageLocation {
    /// The connected provider's display name. `BridgeStorageLocation` carries the
    /// connection details; the name is just its provider, so this maps to the
    /// `BridgeCloudProvider` case and reuses its `displayName`. A library that
    /// a computer keeps shows the computer's name.
    public var displayName: String {
        switch self {
        case .s3: return BridgeCloudProvider.s3.displayName
        case .dropbox: return BridgeCloudProvider.dropbox.displayName
        case .oneDrive: return BridgeCloudProvider.oneDrive.displayName
        case .cloudKit: return BridgeCloudProvider.cloudKit.displayName
        case .storageService:
            return BridgeCloudProvider.storageService.displayName
        case .ownComputer(let computer):
            return computer ?? BridgeCloudProvider.ownComputer.displayName
        @unknown default: return "\(self)"
        }
    }
}

/// Resolve a cloud provider's name through the catalog. Used for the
/// translatable cases (S3-compatible, kept on a computer, and local-only when
/// `provider` is nil) — the brand-name providers return `nil` from the bridge and use `displayName`
/// directly, so they shouldn't reach the fallback below.
public func localizedCloudProviderName(provider: BridgeCloudProvider?) -> String
{
    guard let key = bridgeCloudProviderLabelKey(provider: provider) else {
        // No catalog key means a brand-name provider (proper noun); its
        // passthrough name is correct. `provider` is non-nil here because nil
        // maps to the local-only key above.
        guard let provider else {
            preconditionFailure("nil provider must map to the local-only key")
        }
        return provider.displayName
    }
    return localizedCoreString(key)
}

extension BridgeStorageLocation {
    /// The provider with the account or bucket a library is in, as restore
    /// rows and library rows show it: "Dropbox · ana@example.com", "S3-compatible ·
    /// bucket (endpoint)", "iCloud". The endpoint is the one the person entered;
    /// Amazon S3 has none, so its region names the place instead. A Dropbox or
    /// OneDrive location coven hasn't set up has no account yet.
    public var accountLine: String {
        switch self {
        case .dropbox(_, let account?, _), .oneDrive(_, _, let account?, _):
            String(
                localized: "\(displayName) · \(account)",
                comment:
                    "A storage provider and the account a library is in, such as Dropbox · ana@example.com"
            )
        case .s3(let bucket, let region, let endpoint, _):
            String(
                localized: "\(displayName) · \(bucket) (\(endpoint ?? region))",
                comment:
                    "An S3 library's provider, bucket, and endpoint (or region, for Amazon S3)"
            )
        case .dropbox, .oneDrive, .cloudKit, .ownComputer, .storageService:
            displayName
        }
    }

    /// The signed-in account a Dropbox or OneDrive library is in, once coven
    /// has set it up; the other kinds of storage have none.
    public var accountLabel: String? {
        switch self {
        case .dropbox(_, let account, _), .oneDrive(_, _, let account, _):
            account
        case .s3, .cloudKit, .ownComputer, .storageService: nil
        }
    }

    /// The name and web address of the folder a Dropbox or OneDrive library
    /// is in, as the signed-in account named them at this device's latest
    /// connection; Dropbox's App folder and the other kinds of storage have
    /// none.
    public var folderLabel: BridgeFolderLabel? {
        switch self {
        case .dropbox(_, _, let folder), .oneDrive(_, _, _, let folder): folder
        case .s3, .cloudKit, .ownComputer, .storageService: nil
        }
    }
}

extension BridgeSavedRestoreCodeInfo {
    /// Where the library is stored: its `accountLine`, or that a computer keeps
    /// it when the code does not name that computer.
    public var placeLine: String {
        location?.accountLine ?? BridgeCloudProvider.ownComputer.displayName
    }
}
