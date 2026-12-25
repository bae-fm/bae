use std::cell::Cell;

use super::*;

thread_local! {
    static DECODES: Cell<usize> = const { Cell::new(0) };
}

pub(super) fn record_decode() {
    DECODES.set(DECODES.get() + 1);
}

#[test]
fn filters_trimmed_lines_by_graphemes_in_reading_order() {
    let three = "e\u{301}".repeat(3);
    let eighty = "👨‍👩‍👦".repeat(80);
    let eighty_one = "a".repeat(81);
    let lines = [
        "  ab ".to_owned(),
        format!("  {three} "),
        eighty_one,
        format!("\t{eighty}\n"),
        " LBL-1001 ".to_owned(),
    ];
    assert_eq!(
        lines.iter().filter_map(|line| import_line(line)).collect::<Vec<_>>(),
        [three, eighty, "LBL-1001".to_owned()]
    );
}

#[test]
fn applies_orientation_before_import_preparation() {
    let pixels = decode_upright(include_bytes!("../artwork/fixtures/oriented-code.jpg")).unwrap();
    assert_eq!(pixels.dimensions(), (900, 500));
    assert_eq!(prepare_for_import(pixels).dimensions(), (900, 500));

    let pixels = decode_upright(include_bytes!("../artwork/fixtures/duplicate-codes.png")).unwrap();
    assert_eq!(prepare_for_import(pixels).dimensions(), (800, 467));
}

#[test]
fn reports_a_missing_recognition_model() {
    let result = load_models(DETECTION_MODEL, &[]);
    assert!(matches!(
        result,
        Err(BridgeArtworkUnreadable::Unreadable { detail })
            if detail.starts_with("Could not load the artwork text recognition model")
    ));
}

#[test]
fn distinguishes_blank_and_unreadable_images() {
    let analyzer = GpuiArtworkAnalyzer::new();
    let blank = analyzer.analyze(include_bytes!("../artwork/fixtures/blank.png").to_vec()).unwrap();
    assert!(blank.text_lines.is_empty());
    assert!(blank.barcodes.is_empty());
    assert!(matches!(
        analyzer.analyze(vec![1, 2, 3]),
        Err(BridgeArtworkUnreadable::Unreadable { detail })
            if detail.starts_with("Could not decode the artwork image")
    ));
}

#[test]
fn shares_one_decode_between_barcode_and_text_readers() {
    let bytes = include_bytes!("../artwork/fixtures/duplicate-codes.png");
    let before = DECODES.get();
    let analysis = GpuiArtworkAnalyzer::new().analyze(bytes.to_vec()).unwrap();
    assert_eq!(DECODES.get() - before, 1);
    assert_eq!(analysis.barcodes, ["0123456789012"]);
    assert!(
        analysis
            .text_lines
            .iter()
            .flat_map(|line| line.split_whitespace())
            .any(|word| word == "LBL-1001"),
        "{analysis:?}"
    );
}

#[test]
fn composes_each_layer_scaled_into_its_place_over_the_earlier() {
    // A RenderImage's pixels are BGRA, here two white, then two red.
    let pixels = [[255, 255, 255, 255], [0, 0, 255, 255]];
    let layer = |colour: usize| {
        let buffer = image::RgbaImage::from_pixel(2, 2, image::Rgba(pixels[colour]));
        Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]))
    };
    let place = |x, y, side| {
        Bounds::new(
            point(DevicePixels(x), DevicePixels(y)),
            size(DevicePixels(side), DevicePixels(side)),
        )
    };
    let raster = size(DevicePixels(4), DevicePixels(2));
    // The white layer reaches past the raster, and the red one covers its right half.
    let composed = compose(raster, &[(place(-1, -1, 4), layer(0)), (place(2, 0, 2), layer(1))]);
    assert_eq!(composed.dimensions(), (4, 2));
    assert_eq!(composed.into_raw(), [255, 255, 76, 76, 255, 255, 76, 76]);
}
