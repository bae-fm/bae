use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Probe-verified content type for files stored in the library, stored as a MIME
/// string in the database.
///
/// Every audio variant names a codec we actually decode. Constructed only by
/// bae-library's audio probe (from `AVCodecID`) or by
/// [`ContentType::from_mime`] (reading a stored MIME back). An extension-based
/// guess goes through [`crate::content_type_hint::ContentTypeHint`] and
/// never produces a `ContentType`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentType {
    // Audio
    Flac,
    Mp3,
    Ape,
    Alac,
    Aac,
    Pcm,
    Opus,
    Vorbis,
    WavPack,
    Dsd,
    // Images
    Jpeg,
    Png,
    Gif,
    Webp,
    Bmp,
    Svg,
    // Text
    PlainText,
    // Other
    Pdf,
    OctetStream,
    Other(String),
}

impl ContentType {
    /// MIME type string (e.g., "audio/flac", "image/jpeg").
    ///
    /// For ALAC this returns the private MIME `"audio/alac"`; IANA's
    /// `"audio/mp4"` is ambiguous (it covers AAC-in-MP4 too) and can't
    /// round-trip both variants through [`Self::from_mime`]. An audio value
    /// names the codec, never served bytes: an HTTP `Content-Type` names their
    /// container ([`crate::audio_container::AudioContainer::http_mime`]).
    pub fn as_str(&self) -> &str {
        match self {
            Self::Flac => "audio/flac",
            Self::Mp3 => "audio/mpeg",
            Self::Ape => "audio/x-ape",
            Self::Alac => "audio/alac",
            Self::Aac => "audio/aac",
            Self::Pcm => "audio/pcm",
            Self::Opus => "audio/opus",
            Self::Vorbis => "audio/vorbis",
            Self::WavPack => "audio/wavpack",
            Self::Dsd => "audio/dsd",
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
            Self::Bmp => "image/bmp",
            Self::Svg => "image/svg+xml",
            Self::PlainText => "text/plain",
            Self::Pdf => "application/pdf",
            Self::OctetStream => "application/octet-stream",
            Self::Other(s) => s,
        }
    }

    /// Parse from a MIME type string (as stored in the database).
    ///
    /// Every audio variant's [`Self::as_str`] value has a matching arm here —
    /// otherwise a stored value would read back as `Other(...)` and lose its
    /// codec.
    pub fn from_mime(s: &str) -> Self {
        match s {
            "audio/flac" => Self::Flac,
            "audio/mpeg" => Self::Mp3,
            "audio/x-ape" | "audio/ape" => Self::Ape,
            "audio/alac" => Self::Alac,
            "audio/aac" => Self::Aac,
            "audio/pcm" => Self::Pcm,
            "audio/opus" => Self::Opus,
            "audio/vorbis" => Self::Vorbis,
            "audio/wavpack" => Self::WavPack,
            "audio/dsd" => Self::Dsd,
            "image/jpeg" => Self::Jpeg,
            "image/png" => Self::Png,
            "image/gif" => Self::Gif,
            "image/webp" => Self::Webp,
            "image/bmp" => Self::Bmp,
            "image/svg+xml" => Self::Svg,
            "text/plain" => Self::PlainText,
            "application/pdf" => Self::Pdf,
            "application/octet-stream" => Self::OctetStream,
            other => Self::Other(other.to_string()),
        }
    }

    /// File extension for this content type (e.g., "flac", "mp3").
    #[cfg(any(test, feature = "test-utils"))]
    pub fn file_extension(&self) -> &str {
        match self {
            Self::Flac => "flac",
            Self::Mp3 => "mp3",
            Self::Ape => "ape",
            Self::Alac => "m4a",
            Self::Aac => "m4a",
            Self::Pcm => "wav",
            Self::Opus => "opus",
            Self::Vorbis => "ogg",
            Self::WavPack => "wv",
            Self::Dsd => "dsf",
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Gif => "gif",
            Self::Webp => "webp",
            Self::Bmp => "bmp",
            Self::Svg => "svg",
            Self::PlainText => "txt",
            Self::Pdf => "pdf",
            Self::OctetStream => "bin",
            Self::Other(_) => "bin",
        }
    }

    pub fn is_audio(&self) -> bool {
        self.is_supported_audio() || matches!(self, Self::Other(s) if s.starts_with("audio/"))
    }

    /// Whether bae has a concrete decoder-backed audio variant for this type.
    /// An arbitrary stored `audio/*` MIME remains audio for display and
    /// diagnostics, but it is not an importable source.
    pub fn is_supported_audio(&self) -> bool {
        matches!(
            self,
            Self::Flac
                | Self::Mp3
                | Self::Ape
                | Self::Alac
                | Self::Aac
                | Self::Pcm
                | Self::Opus
                | Self::Vorbis
                | Self::WavPack
                | Self::Dsd
        )
    }

    /// Whether this codec preserves a source sample width that can be shown as
    /// bit depth. Perceptual codecs may report a coded-word width, but that is
    /// not source sample bit depth.
    pub fn is_lossless_audio(&self) -> bool {
        matches!(self, Self::Flac | Self::Ape | Self::Alac | Self::Pcm | Self::WavPack | Self::Dsd)
    }

    pub fn is_image(&self) -> bool {
        matches!(self, Self::Jpeg | Self::Png | Self::Gif | Self::Webp | Self::Bmp | Self::Svg)
            || matches!(self, Self::Other(s) if s.starts_with("image/"))
    }

    /// Formats decoded and normalized when an image is used as cover artwork.
    pub const SUPPORTED_COVERS: [Self; 4] = [Self::Jpeg, Self::Png, Self::Gif, Self::Webp];

    /// Whether this is one of [`Self::SUPPORTED_COVERS`].
    pub fn is_supported_cover(&self) -> bool {
        Self::SUPPORTED_COVERS.contains(self)
    }

    /// The most bytes of a file's start [`Self::opens_with`] reads.
    pub const IMAGE_HEADER_LEN: usize = 12;

    /// Whether `header`, a file's first bytes, opens as this image format's
    /// files do: its magic bytes, with no deeper parse. A header shorter than
    /// the format's magic doesn't. `None` for a type bae knows no magic for:
    /// SVG, which is text, and every type that is no raster image.
    pub fn opens_with(&self, header: &[u8]) -> Option<bool> {
        let magic: &[(usize, &[u8])] = match self {
            Self::Jpeg => &[(0, &[0xFF, 0xD8, 0xFF])],
            Self::Png => &[(0, &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])],
            Self::Webp => &[(0, b"RIFF"), (8, b"WEBP")],
            // GIF87a and GIF89a share the prefix.
            Self::Gif => &[(0, b"GIF8")],
            Self::Bmp => &[(0, b"BM")],
            _ => return None,
        };
        Some(
            magic
                .iter()
                .all(|(offset, bytes)| header.get(*offset..offset + bytes.len()) == Some(*bytes)),
        )
    }

    /// Short human-readable name for UI display (e.g., "FLAC", "JPEG").
    pub fn display_name(&self) -> &str {
        match self {
            Self::Flac => "FLAC",
            Self::Mp3 => "MP3",
            Self::Ape => "APE",
            Self::Alac => "ALAC",
            Self::Aac => "AAC",
            Self::Pcm => "PCM",
            Self::Opus => "Opus",
            Self::Vorbis => "Vorbis",
            Self::WavPack => "WavPack",
            Self::Dsd => "DSD",
            Self::Jpeg => "JPEG",
            Self::Png => "PNG",
            Self::Gif => "GIF",
            Self::Webp => "WebP",
            Self::Bmp => "BMP",
            Self::Svg => "SVG",
            Self::PlainText => "Text",
            Self::Pdf => "PDF",
            Self::OctetStream => "Binary",
            Self::Other(s) => s,
        }
    }
}

impl std::fmt::Display for ContentType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ContentType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ContentType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(ContentType::from_mime(&s))
    }
}

#[cfg(test)]
#[path = "content_type_tests.rs"]
mod tests;
