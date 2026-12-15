import BaeKit
import Foundation

extension BridgeFile {
    /// File size formatted for the current locale, e.g. "35 MB". The core emits
    /// the raw byte count; the UI formats it.
    public var fileSizeText: String {
        fileSize.fileSizeText
    }
}
