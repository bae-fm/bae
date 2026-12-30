//! Reads a compressed dump with the decompression on a thread of its own,
//! which takes longer than reading what comes out of it.

use crate::BuildError;
use std::io::Read;
use std::sync::mpsc;

const CHUNK: usize = 1 << 20;

/// Run `read` over the bytes `decoder` decompresses.
pub(crate) fn ahead<T>(
    mut decoder: impl Read + Send,
    read: impl FnOnce(Decompressed) -> Result<T, BuildError>,
) -> Result<T, BuildError> {
    std::thread::scope(|scope| {
        let (sender, receiver) = mpsc::sync_channel::<Vec<u8>>(16);
        let decompressor = scope.spawn(move || -> Result<(), BuildError> {
            loop {
                let mut chunk = vec![0; CHUNK];
                let length = decoder.read(&mut chunk).map_err(BuildError::Dump)?;
                chunk.truncate(length);
                // A send fails when the reader has stopped on an error, which
                // it reports.
                if length == 0 || sender.send(chunk).is_err() {
                    return Ok(());
                }
            }
        });
        let answer = read(Decompressed { receiver, chunk: Vec::new(), at: 0 });
        match decompressor.join() {
            Ok(decompressed) => decompressed.and(answer),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}

/// The bytes the decompressor sends, as a reader.
pub(crate) struct Decompressed {
    receiver: mpsc::Receiver<Vec<u8>>,
    chunk: Vec<u8>,
    at: usize,
}

impl Read for Decompressed {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        if self.at == self.chunk.len() {
            let Ok(chunk) = self.receiver.recv() else { return Ok(0) };
            self.chunk = chunk;
            self.at = 0;
        }
        let length = out.len().min(self.chunk.len() - self.at);
        out[..length].copy_from_slice(&self.chunk[self.at..self.at + length]);
        self.at += length;
        Ok(length)
    }
}
