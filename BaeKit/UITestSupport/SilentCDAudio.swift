import Foundation

/// Silent CD audio, for a UI test's library fixture to play.
public enum SilentCDAudio {
    /// Samples a second of CD audio.
    private static let sampleRate = 44_100

    /// A stereo 16-bit WAV of `seconds` of silence at the CD sample rate.
    public static func wav(seconds: Int) -> Data {
        let channels = 2
        let bytesPerSample = 2
        let dataSize = UInt32(seconds * sampleRate * channels * bytesPerSample)
        var wav = Data()
        func append<T: FixedWidthInteger>(_ value: T) {
            withUnsafeBytes(of: value.littleEndian) {
                wav.append(contentsOf: $0)
            }
        }
        wav.append(contentsOf: Array("RIFF".utf8))
        append(UInt32(36) + dataSize)
        wav.append(contentsOf: Array("WAVEfmt ".utf8))
        append(UInt32(16))
        append(UInt16(1))
        append(UInt16(channels))
        append(UInt32(sampleRate))
        append(UInt32(sampleRate * channels * bytesPerSample))
        append(UInt16(channels * bytesPerSample))
        append(UInt16(bytesPerSample * 8))
        wav.append(contentsOf: Array("data".utf8))
        append(dataSize)
        wav.append(Data(count: Int(dataSize)))
        return wav
    }
}
