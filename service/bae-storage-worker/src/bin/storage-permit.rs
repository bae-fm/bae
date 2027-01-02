//! Makes the key pair that signs the permits of bae's storage service, and
//! signs them (spec/bae.md §10.2):
//!
//!     storage-permit make-key <key file>
//!     storage-permit sign <key file> <library id> <number> <bytes> <end>
//!
//! `make-key` writes the private half to a new file that its owner alone reads,
//! and prints the public half for the service's settings. `sign` prints the
//! permit: the library may store that many bytes until the Unix second `end`,
//! and a permit with a higher number replaces one with a lower.

use coven_service::{PermitKeys, SecretText, StoragePermit, StoreId};
use std::error::Error;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::ExitCode;

const USAGE: &str = "storage-permit make-key <key file>\n\
     storage-permit sign <key file> <library id> <number> <bytes> <end>";

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["make-key", file] => {
            let keys = PermitKeys::generate()?;
            write_key(file, &keys)?;
            println!("{}", keys.public());
        }
        ["sign", file, library, number, bytes, end] => {
            let keys = read_key(file)?;
            let library = StoreId(library.parse()?);
            let permit =
                StoragePermit::sign(&keys, library, number.parse()?, bytes.parse()?, end.parse()?);
            println!("{permit}");
        }
        _ => {
            eprintln!("{USAGE}");
            return Ok(ExitCode::FAILURE);
        }
    }
    Ok(ExitCode::SUCCESS)
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: the key file of the person who signs permits, which coven does not own"
)]
fn write_key(path: &str, keys: &PermitKeys) -> Result<(), Box<dyn Error>> {
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
    writeln!(file, "{}", keys.secret_text().as_str())?;
    Ok(file.sync_all()?)
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: the key file of the person who signs permits, which coven does not own"
)]
fn read_key(path: &str) -> Result<PermitKeys, Box<dyn Error>> {
    let text = SecretText::new(std::fs::read_to_string(path)?);
    Ok(PermitKeys::parse(&SecretText::new(text.as_str().trim_end().to_owned()))?)
}
