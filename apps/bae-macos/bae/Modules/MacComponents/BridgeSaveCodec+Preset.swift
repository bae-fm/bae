import BaeKit
import Foundation

extension BridgeSaveCodec {
    /// The format this codec saves as, as core reads it.
    public var format: BridgeSaveFormat { bridgeSaveCodecFormat(codec: self) }

    /// The lossless family's bit depth; nil for lossy codecs.
    public var bitDepth: BridgeSaveBitDepth? {
        switch self {
        case .flac(let bitDepth), .wav(let bitDepth), .aiff(let bitDepth):
            bitDepth
        case .mp3, .aac, .opusOgg:
            nil
        }
    }

    /// The lossy family's bitrate; nil for lossless codecs.
    public var bitrateKbps: UInt32? {
        switch self {
        case .mp3(let bitrateKbps), .aac(let bitrateKbps),
            .opusOgg(let bitrateKbps):
            bitrateKbps
        case .flac, .wav, .aiff:
            nil
        }
    }

    /// The extension of the files this codec writes, as core gives it.
    public var fileExtension: String { bridgeSaveCodecExtension(codec: self) }
}
