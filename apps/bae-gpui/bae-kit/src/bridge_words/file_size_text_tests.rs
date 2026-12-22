use super::{
    percent_points, strings, transfer_throughput, BridgeText, ShownBytesProgress, ShownFileSize,
    ShownText,
};

mod boards_sizes {
    use super::*;

    macro_rules! cases {
        ($($name:ident: $bytes:literal => $expected:literal),+ $(,)?) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!(ShownFileSize::new($bytes).text(&strings("en-US")), $expected);
                }
            )+
        };
    }

    cases! {
        rounds_gigabytes: 3_860_000_000 => "3.9 GB",
        fractional_gigabytes: 1_200_000_000 => "1.2 GB",
        whole_megabytes: 420_000_000 => "420 MB",
        one_gigabyte: 1_000_000_000 => "1 GB",
        whole_gigabytes: 20_000_000_000 => "20 GB",
        fractional_megabytes: 6_400_000 => "6.4 MB",
        whole_kilobytes: 6_000 => "6 KB",
        zero_bytes: 0 => "0 B",
        one_byte: 1 => "1 B",
        largest_byte_count: 999 => "999 B",
        one_kilobyte: 1_000 => "1 KB",
        rounds_kilobytes: 1_050 => "1.1 KB",
    }
}

#[test]
fn rounds_up_a_unit() {
    let strings = strings("en-US");
    assert_eq!(ShownFileSize::new(999_900).text(&strings), "999.9 KB");
    assert_eq!(ShownFileSize::new(999_949).text(&strings), "999.9 KB");
    assert_eq!(ShownFileSize::new(999_950).text(&strings), "1 MB");
    assert_eq!(ShownFileSize::new(999_960).text(&strings), "1 MB");
    assert_eq!(ShownFileSize::new(999_960_000_000).text(&strings), "1 TB");
}

#[test]
fn largest_unit() {
    let strings = strings("en-US");
    assert_eq!(ShownFileSize::new(12_000_000_000_000_000).text(&strings), "12,000 TB");
    assert_eq!(ShownFileSize::new(u64::MAX).text(&strings), "18,446,744.1 TB");
}

#[test]
fn locale_separator() {
    assert_eq!(ShownFileSize::new(3_860_000_000).text(&strings("de-DE")), "3,9\u{a0}GB");
}

#[test]
fn locale_units() {
    let fr = strings("fr-FR");
    assert_eq!(ShownFileSize::new(3_860_000_000).text(&fr), "3,9\u{202f}Go");
    assert_eq!(ShownFileSize::new(420_000_000).text(&fr), "420\u{202f}Mo");
    assert_eq!(
        ShownFileSize::new(3_860_000_000).text(&strings("uk-UA")).replace('\u{a0}', " "),
        "3,9 ГБ"
    );
    assert_eq!(ShownFileSize::new(1).text(&fr).replace(['\u{a0}', '\u{202f}'], " "), "1 o");
}

#[test]
fn desktop_file_size_progress_rate_and_percent() {
    let en = strings("en-US");
    let ja = strings("ja-JP");
    let done = ShownFileSize::new(1_000_000).text(&ja);
    let total = ShownFileSize::new(4_000_000).text(&ja);
    assert_eq!(ShownBytesProgress::new(1_000_000, 4_000_000).text(&ja), format!("{total}中{done}"));
    assert_eq!(transfer_throughput(None, &en), None);
    assert_eq!(transfer_throughput(Some(0), &en), None);
    assert_eq!(transfer_throughput(Some(1_000_000), &en).as_deref(), Some("1 MB/s"));
    assert_eq!(percent_points(None, &en), "");
    assert_eq!(percent_points(Some(0), &en), "0%");
    assert_eq!(percent_points(Some(100), &en), "100%");
}

#[test]
fn desktop_file_size_reuses_rounded_text() {
    let en = strings("en-US");
    let mut label = ShownText::default();
    assert_eq!(label.text(Some(ShownFileSize::new(1_001)), &en, BridgeText::text), "1 KB");
    assert_eq!(
        label.text(Some(ShownFileSize::new(1_049)), &en, |_, _| panic!("rounded size changed")),
        "1 KB"
    );
    assert_eq!(label.text(Some(ShownFileSize::new(1_050)), &en, BridgeText::text), "1.1 KB");
}
