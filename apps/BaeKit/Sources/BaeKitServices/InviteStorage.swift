import BaeKit
import Foundation

/// What the invited person reaches the library's storage with: the account
/// they sign in to, named for the provider, or on S3 a key. A computer that
/// keeps the library asks for neither, and so does bae cloud.
public enum InviteStorage: Equatable, Sendable {
    case dropbox
    case oneDrive
    case iCloud
    case s3
    /// What keeps the library lets the invited person in itself.
    case keeper

    /// The storage the library is on.
    public init(_ storage: BridgeStorageLocation) {
        switch storage {
        case .dropbox: self = .dropbox
        case .oneDrive: self = .oneDrive
        case .cloudKit: self = .iCloud
        case .s3: self = .s3
        case .ownComputer, .storageService: self = .keeper
        }
    }

    /// The access an invite form holds, or nil while it is incomplete: on
    /// S3 this device's own key, or the key made for the person once both
    /// its fields are typed; with an account the trimmed email. What keeps
    /// the library needs nothing typed.
    public func access(
        email: String,
        keyId: String,
        secret: String,
        usesOwnKey: Bool
    ) -> BridgeInviteAccess? {
        switch self {
        case .s3:
            if usesOwnKey { return .heldS3AccessKey }
            if keyId.isEmpty || secret.isEmpty { return nil }
            return .s3AccessKey(accessKeyId: keyId, secretAccessKey: secret)
        case .dropbox, .oneDrive, .iCloud:
            let trimmed = email.trimmingCharacters(in: .whitespaces)
            return trimmed.isEmpty ? nil : .providerAccount(email: trimmed)
        case .keeper:
            return .keeper
        }
    }
}
