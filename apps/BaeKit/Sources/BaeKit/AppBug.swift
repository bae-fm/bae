/// What the apps' code says of a bug it found. The crash reporter gets
/// `uploadDescription`, and the device's log gets `localText`.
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

    public init(_ detail: StaticString, localDetail: String? = nil) {
        self.detail = detail
        self.localDetail = localDetail
        errorType = nil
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
