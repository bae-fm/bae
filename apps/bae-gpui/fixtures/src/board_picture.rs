/// The file of the board picture named `name`.
#[expect(clippy::disallowed_methods, reason = "The shot reads a Bazel fixture outside the library")]
pub fn board_picture_bytes(name: &str) -> Vec<u8> {
    let path = std::path::Path::new("design/system/assets/Artwork").join(format!("{name}.jpg"));
    std::fs::read(path).expect("Bazel stages the board pictures")
}
