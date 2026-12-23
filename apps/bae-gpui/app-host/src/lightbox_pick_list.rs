mod lightbox;
mod pick_list;
mod s3_key_fields;
mod thumbnail_strip;

/// A blank PNG, `width` by `height`.
fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::new(width, height).write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}
