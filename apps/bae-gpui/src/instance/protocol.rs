use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::PathBuf;

use super::{Edition, OpenRequest};

const MAGIC: &[u8; 4] = b"BAEI";
const VERSION: u8 = 1;
const MAX_FRAME: usize = 4 * 1024 * 1024;
const MAX_ARGUMENTS: usize = 65_536;

pub(super) fn greet(stream: &mut impl Write, edition: Edition) -> io::Result<()> {
    let edition = match edition {
        Edition::Bae => 0,
        Edition::Baeium => 1,
    };
    stream.write_all(&[MAGIC[0], MAGIC[1], MAGIC[2], MAGIC[3], VERSION, edition])
}

pub(super) fn read_greeting(stream: &mut impl Read) -> io::Result<Edition> {
    let mut greeting = [0; 6];
    stream.read_exact(&mut greeting)?;
    if &greeting[..4] != MAGIC || greeting[4] != VERSION {
        return Err(invalid("incompatible local launch protocol"));
    }
    match greeting[5] {
        0 => Ok(Edition::Bae),
        1 => Ok(Edition::Baeium),
        _ => Err(invalid("unknown player edition")),
    }
}

#[repr(u8)]
pub(super) enum Reply {
    Accepted = 0,
    Closing = 1,
    Full = 2,
    Closed = 3,
    Invalid = 4,
}

impl Reply {
    pub(super) fn read(stream: &mut impl Read) -> io::Result<Self> {
        let mut reply = [0];
        stream.read_exact(&mut reply)?;
        match reply[0] {
            0 => Ok(Self::Accepted),
            1 => Ok(Self::Closing),
            2 => Ok(Self::Full),
            3 => Ok(Self::Closed),
            4 => Ok(Self::Invalid),
            _ => Err(invalid("unknown local launch reply")),
        }
    }

    pub(super) fn write(self, stream: &mut impl Write) -> io::Result<()> {
        stream.write_all(&[self as u8])
    }
}

pub(super) struct Frame(Vec<u8>);

impl Frame {
    pub(super) fn encode(request: &OpenRequest) -> io::Result<Self> {
        if request.arguments.len() > MAX_ARGUMENTS || !request.directory.is_absolute() {
            return Err(invalid("invalid open request argument count or working directory"));
        }
        let mut bytes = Vec::new();
        bytes.push(VERSION);
        bytes.extend_from_slice(&(request.arguments.len() as u32).to_le_bytes());
        append_native(&mut bytes, request.directory.as_os_str())?;
        for argument in &request.arguments {
            append_native(&mut bytes, argument)?;
        }
        Ok(Self(bytes))
    }

    pub(super) fn read(stream: &mut impl Read) -> io::Result<Self> {
        let mut length = [0; 4];
        stream.read_exact(&mut length)?;
        let length = u32::from_le_bytes(length) as usize;
        if !(9..=MAX_FRAME).contains(&length) {
            return Err(invalid("invalid open request frame length"));
        }
        let mut bytes = vec![0; length];
        stream.read_exact(&mut bytes)?;
        Ok(Self(bytes))
    }

    pub(super) fn write(&self, stream: &mut impl Write) -> io::Result<()> {
        stream.write_all(&(self.0.len() as u32).to_le_bytes())?;
        stream.write_all(&self.0)
    }

    pub(super) fn decode(&self) -> io::Result<OpenRequest> {
        let mut bytes = self.0.as_slice();
        if take::<1>(&mut bytes)? != [VERSION] {
            return Err(invalid("incompatible open request version"));
        }
        let count = u32::from_le_bytes(take(&mut bytes)?) as usize;
        let directory = PathBuf::from(read_native(&mut bytes)?);
        if count > MAX_ARGUMENTS || count > bytes.len() / 4 || !directory.is_absolute() {
            return Err(invalid("invalid open request argument count or working directory"));
        }
        let mut arguments = Vec::with_capacity(count);
        for _ in 0..count {
            arguments.push(read_native(&mut bytes)?);
        }
        if !bytes.is_empty() {
            return Err(invalid("trailing bytes in open request"));
        }
        Ok(OpenRequest { directory, arguments })
    }
}

fn take<const N: usize>(bytes: &mut &[u8]) -> io::Result<[u8; N]> {
    let (head, tail) =
        bytes.split_first_chunk().ok_or_else(|| invalid("truncated open request"))?;
    *bytes = tail;
    Ok(*head)
}

fn read_native(bytes: &mut &[u8]) -> io::Result<OsString> {
    let length = u32::from_le_bytes(take(bytes)?) as usize;
    let (value, tail) =
        bytes.split_at_checked(length).ok_or_else(|| invalid("truncated open request argument"))?;
    *bytes = tail;
    decode_native(value)
}

fn append_length(bytes: &mut Vec<u8>, length: usize) -> io::Result<()> {
    if length > MAX_FRAME - bytes.len() || MAX_FRAME - bytes.len() - length < 4 {
        return Err(invalid("open request exceeds the frame limit"));
    }
    bytes.extend_from_slice(&(length as u32).to_le_bytes());
    Ok(())
}

#[cfg(unix)]
fn append_native(bytes: &mut Vec<u8>, value: &OsStr) -> io::Result<()> {
    use std::os::unix::ffi::OsStrExt;

    let value = value.as_bytes();
    if value.contains(&0) {
        return Err(invalid("open request contains a NUL byte"));
    }
    append_length(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

#[cfg(unix)]
fn decode_native(value: &[u8]) -> io::Result<OsString> {
    use std::os::unix::ffi::OsStrExt;

    if value.contains(&0) {
        return Err(invalid("open request contains a NUL byte"));
    }
    Ok(OsStr::from_bytes(value).into())
}

#[cfg(windows)]
fn append_native(bytes: &mut Vec<u8>, value: &OsStr) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    let length = value
        .encode_wide()
        .count()
        .checked_mul(2)
        .ok_or_else(|| invalid("open request exceeds the frame limit"))?;
    append_length(bytes, length)?;
    for unit in value.encode_wide() {
        if unit == 0 {
            return Err(invalid("open request contains a NUL code unit"));
        }
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    Ok(())
}

#[cfg(windows)]
fn decode_native(value: &[u8]) -> io::Result<OsString> {
    use std::os::windows::ffi::OsStringExt;

    let (pairs, remainder) = value.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err(invalid("open request contains a truncated UTF-16 code unit"));
    }
    let units: Vec<_> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    if units.contains(&0) {
        return Err(invalid("open request contains a NUL code unit"));
    }
    Ok(OsString::from_wide(&units))
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
