import Foundation

/// What the apps' code says of a bug it found. The crash reporter gets
/// `uploadDescription` and `fields`, and the device's log gets `localText`.
public struct AppBug: Sendable, ExpressibleByStringLiteral {
    /// The description that leaves the device. It is a `StaticString` because
    /// Swift builds one only from a literal in the source, so no error's text,
    /// path or name can be in it.
    public let detail: StaticString
    /// What only the device's log adds, such as an id or an error's text.
    public let localDetail: String?
    /// The type of the error the bug is of, whose name comes from the code and
    /// has none of the error's values.
    private let errorType: String?
    /// What the report says of that error, with none of its text
    /// (`errorFields(of:)`).
    public let fields: [BridgeErrorField]

    public init(_ detail: StaticString, localDetail: String? = nil) {
        self.detail = detail
        self.localDetail = localDetail
        errorType = nil
        fields = []
    }

    /// A bug of `error`, whose text is for the log, after `localDetail`.
    public init(
        _ detail: StaticString,
        error: any Error,
        localDetail: String? = nil
    ) {
        self.detail = detail
        self.localDetail = [localDetail, String(reflecting: error)]
            .compactMap(\.self)
            .joined(separator: ": ")
        errorType = String(reflecting: type(of: error))
        fields = Self.errorFields(of: error)
    }

    /// The fields that say what kind of failure `error` is. A bridge
    /// diagnostic has those core gave it. Any other error gives its type and
    /// its code as `NSError` has them: a Swift error's domain is its type's
    /// name and its code its case's number, so neither has a case's values.
    /// `system_error` is the code of the POSIX error it has or was made from.
    /// Its text and `userInfo` stay on the device.
    static func errorFields(of error: any Error) -> [BridgeErrorField] {
        if case BridgeError.Diagnostic(_, _, let fields) = error {
            return fields
        }
        let bridged = error as NSError
        var fields = [
            BridgeErrorField(name: "kind", value: bridged.domain),
            BridgeErrorField(name: "code", value: String(bridged.code)),
        ]
        let chain = sequence(first: bridged) {
            $0.userInfo[NSUnderlyingErrorKey] as? NSError
        }
        if let system = chain.first(where: { $0.domain == NSPOSIXErrorDomain })
        {
            fields.append(
                BridgeErrorField(
                    name: "system_error",
                    value: String(system.code)
                )
            )
        }
        return fields
    }

    public init(stringLiteral value: StaticString) {
        self.init(value)
    }

    public var uploadDescription: String {
        if let errorType {
            "\(detail) (\(errorType))"
        }
        else {
            "\(detail)"
        }
    }

    public var localText: String {
        if let localDetail {
            "\(uploadDescription): \(localDetail)"
        }
        else {
            uploadDescription
        }
    }
}
