use super::*;

#[test]
fn a_block_of_keys_finds_each_key_and_no_other() {
    let keys: [&[u8]; 3] = [b"b123", b"b124", b"c9"];
    let (mut block, mut last) = (Vec::new(), Vec::new());
    for (position, key) in keys.iter().enumerate() {
        append_key(&mut block, &last, key, &[position as u8]);
        last = key.to_vec();
    }
    for (position, key) in keys.iter().enumerate() {
        assert_eq!(find_key(&block, key).unwrap(), Some(&[position as u8][..]));
    }
    for absent in [&b"a"[..], b"b1235", b"d"] {
        assert_eq!(find_key(&block, absent).unwrap(), None);
    }
}

#[test]
fn a_long_list_is_read_back_as_it_was_written() {
    let postings: Vec<Posting> = [(0, 3, 1), (1, 255, 2), (1_000_000, 4, 1)]
        .map(|(document, length, times)| Posting { document, length, times })
        .to_vec();
    let mut read = Vec::new();
    decode_postings(&encode_postings(&postings), &mut read).unwrap();
    assert_eq!(read, postings);

    let chunks = vec![
        Chunk { first: 0, offset: 70, length: 10 },
        Chunk { first: 5_000, offset: 80, length: 7 },
    ];
    let list = WordList::Long { count: 9, chunks };
    assert_eq!(WordList::decode(&list.encode()).unwrap(), list);
}

#[test]
fn an_mbid_is_written_back_as_it_was_read() {
    let mbid = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    assert_eq!(mbid_text(&mbid_bytes(mbid).unwrap()), mbid);
    assert_eq!(mbid_bytes("0a1b2c3d"), None);
}
