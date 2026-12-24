use bae_gpui_fake_core::code_picture;
use bae_gpui_services::{qr_code_decoder::qr_payload, scanner_camera::CameraFrame};

#[test]
fn decodes_qr_code_from_pixel_buffer() {
    let payload = "restore-code-payload";
    let frame = CameraFrame::new(code_picture(payload));

    assert_eq!(qr_payload(&frame).unwrap().as_deref(), Some(payload));
}
