/// What the person does with the formats of Save as, in Settings' list and in
/// the format editor.
enum SaveFormatInteraction: Hashable, Sendable {
    /// Click Add format to add a FLAC format and open its editor.
    case add
    /// Click an existing format to open its editor.
    case open
    /// Choose a codec in the format editor.
    case changeCodec
    /// Choose a codec with a typed name that no write has sent.
    case changeCodecStoringName
    /// Choose a codec with a typed name that another format uses.
    case changeCodecRefusingName
    /// Choose a bit depth for a lossless format.
    case changeBitDepth
    /// Choose a bitrate for a lossy format.
    case changeBitrate
    /// Submit a new name for a format.
    case rename
    /// Click Done with a format's new name in its field.
    case leaveName
    /// Press Return on a format name whose write fails.
    case failRename
    /// Choose the format the format editor already has chosen.
    case keepCodec
    /// Choose the bitrate the format editor already has chosen.
    case keepBitrate
    /// Submit a format name that another format uses.
    case refuseName
    /// Click Done in the format editor.
    case close
    /// Choose Delete in a format’s menu.
    case askToDelete
    /// Confirm deleting a format.
    case delete
}
