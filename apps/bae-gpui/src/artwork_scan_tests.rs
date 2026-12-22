use bae_gpui_bae_kit::ArtworkAnalyzerCallback;
use bae_gpui_services::artwork::GpuiArtworkAnalyzer;

#[test]
fn artwork_scan_preserves_codes() {
    let result = GpuiArtworkAnalyzer::new()
        .analyze(include_bytes!("../services/artwork/fixtures/duplicate-codes.png").to_vec())
        .unwrap();
    assert_eq!(result.barcodes, ["0123456789012"]);
    assert!(
        result
            .text_lines
            .iter()
            .flat_map(|line| line.split_whitespace())
            .any(|word| word == "LBL-1001"),
        "{result:?}"
    );
}
