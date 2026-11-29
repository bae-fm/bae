import Foundation

extension BridgeFileKind {
    /// What kind of file it is, in the viewer's language, as a file's
    /// details and the album page's Files name it ("FLAC audio").
    public var text: String {
        switch self {
        case .audio(let format): String(localized: "\(format) audio")
        case .image(let format): String(localized: "\(format) image")
        case .damagedImage: String(localized: "Damaged image")
        case .cueSheet: String(localized: "Cue sheet")
        case .ripLog: String(localized: "Rip log")
        case .accurateRipReport: String(localized: "AccurateRip report")
        case .playlist: String(localized: "Playlist")
        case .text: String(localized: "Text")
        case .pdf: String(localized: "PDF document")
        case .other: String(localized: "File")
        }
    }
}
