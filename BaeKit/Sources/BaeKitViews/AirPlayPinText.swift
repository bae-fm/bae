/// The text an AirPlay PIN field keeps from an edit.
public func airPlayPinText(_ typed: String, digits: Int) -> String {
    String(typed.filter { $0.isASCII && $0.isNumber }.prefix(digits))
}
