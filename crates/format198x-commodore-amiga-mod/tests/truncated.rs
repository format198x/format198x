//! Modules cut short of their sample data (#119): `decode` still refuses
//! them, `decode_truncated` reads what is there and says what is missing,
//! and `encode_truncated` writes the same short file back.

use format198x_commodore_amiga_mod::{
    DecodeError, EncodeError, Module, Note, Sample, decode, decode_truncated, encode,
    encode_truncated,
};

/// Three samples of 100, 200 and 300 bytes, and two patterns the order table
/// plays.
fn whole() -> Vec<u8> {
    let samples = core::array::from_fn(|i| {
        let len = [100, 200, 300].get(i).copied().unwrap_or(0);
        Sample {
            name_bytes: [b'a' + i as u8; 22],
            data: (0..len).map(|b| (b * 7 + i) as u8).collect(),
            volume: 64,
            finetune_byte: 0,
            repeat_start_words: 0,
            repeat_length_words: 1,
        }
    });
    let mut pattern = [[Note::default(); 4]; 64];
    pattern[0][0] = Note {
        sample: 1,
        period: 428,
        effect: 0,
        param: 0,
    };
    let mut order_table = [0u8; 128];
    order_table[1] = 1;
    let module = Module {
        title_bytes: *b"truncation test\0\0\0\0\0",
        samples,
        song_length: 2,
        order_table,
        restart: 127,
        magic: *b"M.K.",
        patterns: vec![pattern, pattern],
        trailing: Vec::new(),
    };
    encode(&module).expect("encode")
}

#[test]
fn whole_modules_come_back_unchanged_with_nothing_missing() {
    let bytes = whole();
    let (module, truncation) = decode_truncated(&bytes).expect("decode_truncated");
    assert_eq!(module, decode(&bytes).expect("decode"));
    assert!(!truncation.is_truncated());
    assert_eq!(truncation.missing_bytes(), 0);
    assert_eq!(
        encode_truncated(&module, &truncation).expect("encode"),
        bytes
    );
}

#[test]
fn cuts_in_the_sample_data_round_trip_byte_for_byte() {
    let bytes = whole();
    // Inside the last sample, an odd number of bytes, and across two whole
    // samples into the first.
    for (cut, lengths) in [
        (10, [100, 200, 290]),
        (1, [100, 200, 299]),
        (550, [50, 0, 0]),
    ] {
        let short = &bytes[..bytes.len() - cut];
        assert!(
            decode(short).is_err(),
            "decode must still refuse a {cut}-byte cut"
        );

        let (module, truncation) = decode_truncated(short).expect("decode_truncated");
        assert!(truncation.is_truncated());
        assert_eq!(truncation.missing_bytes(), cut, "{cut}-byte cut");
        assert_eq!(&truncation.declared_words()[..3], &[50, 100, 150]);
        let got: Vec<usize> = module.samples[..3].iter().map(|s| s.data.len()).collect();
        assert_eq!(got, lengths, "{cut}-byte cut");
        assert_eq!(module.patterns.len(), 2);
        assert_eq!(module.patterns[0][0][0].period, 428);
        // Each sample holds the start of its original data, not bytes read
        // from the wrong place: a round trip alone cannot show that.
        let original = decode(&bytes).expect("decode the whole module");
        for (i, sample) in module.samples[..3].iter().enumerate() {
            assert_eq!(
                sample.data[..],
                original.samples[i].data[..sample.data.len()],
                "sample {i}"
            );
        }

        assert_eq!(
            encode_truncated(&module, &truncation).expect("encode"),
            short,
            "{cut}-byte cut"
        );
    }
}

#[test]
fn a_cut_into_the_patterns_stays_an_error() {
    let bytes = whole();
    let short = &bytes[..1084 + 1024 + 10];
    assert_eq!(
        decode_truncated(short),
        Err(DecodeError::Truncated {
            what: "pattern data"
        })
    );
}

#[test]
fn decode_points_at_decode_truncated() {
    let bytes = whole();
    let message = decode(&bytes[..bytes.len() - 10])
        .expect_err("refused")
        .to_string();
    assert!(message.contains("decode_truncated"), "{message}");
}

#[test]
fn encode_truncated_refuses_data_longer_than_declared() {
    let bytes = whole();
    let short = &bytes[..bytes.len() - 10];
    let (mut module, truncation) = decode_truncated(short).expect("decode_truncated");
    module.samples[2].data.extend_from_slice(&[0; 20]);
    assert!(encode_truncated(&module, &truncation).is_err());
}

/// A module with one 3000-byte sample of noise-like PCM, `stored` patterns,
/// and the order table given. The sample is long enough that the block after
/// the last pattern is real sample data, so the pattern-data check decides
/// the count rather than the end of the file.
fn with_orders(stored: usize, song_length: u8, orders: &[(usize, u8)]) -> (Vec<u8>, Vec<u8>) {
    let mut state = 0x2545_f491_u32;
    let pcm: Vec<u8> = (0..3000)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (state >> 16) as u8
        })
        .collect();
    let samples = core::array::from_fn(|i| Sample {
        name_bytes: [0; 22],
        data: if i == 0 { pcm.clone() } else { Vec::new() },
        volume: 64,
        finetune_byte: 0,
        repeat_start_words: 0,
        repeat_length_words: 1,
    });
    let mut pattern = [[Note::default(); 4]; 64];
    pattern[0][0] = Note {
        sample: 1,
        period: 428,
        effect: 0,
        param: 0,
    };
    let mut order_table = [0u8; 128];
    for &(slot, number) in orders {
        order_table[slot] = number;
    }
    let module = Module {
        title_bytes: [0; 20],
        samples,
        song_length,
        order_table,
        restart: 127,
        magic: *b"M.K.",
        patterns: vec![pattern; stored],
        trailing: Vec::new(),
    };
    (encode(&module).expect("encode"), pcm)
}

#[test]
fn junk_in_unplayed_order_entries_does_not_add_patterns() {
    // The song plays patterns 0 and 1; slot 100 holds a leftover 60, as real
    // files do. ProTracker's whole-table count would be 61.
    let (bytes, pcm) = with_orders(2, 2, &[(1, 1), (100, 60)]);
    let short = &bytes[..bytes.len() - 100];
    let (module, truncation) = decode_truncated(short).expect("decode_truncated");
    assert_eq!(module.patterns.len(), 2);
    assert_eq!(module.samples[0].data[..], pcm[..2900]);
    assert_eq!(truncation.missing_bytes(), 100);
    assert_eq!(
        encode_truncated(&module, &truncation).expect("encode"),
        short
    );
}

#[test]
fn a_stored_pattern_only_unplayed_entries_name_is_kept() {
    // The song plays only pattern 0; slot 5 names pattern 1, which is
    // stored. It reads as pattern data, so it is kept.
    let (bytes, pcm) = with_orders(2, 1, &[(5, 1)]);
    let short = &bytes[..bytes.len() - 100];
    let (module, _) = decode_truncated(short).expect("decode_truncated");
    assert_eq!(module.patterns.len(), 2);
    assert_eq!(module.samples[0].data[..], pcm[..2900]);
}

#[test]
fn a_cut_of_whole_patterns_is_not_read_as_fewer_patterns() {
    // Cut 1024 or 2048 bytes, one or two patterns' worth, from the end of
    // the sample: what is left still divides into whole patterns, so file
    // size alone would read one or zero patterns and take the sample from
    // pattern 1's bytes. The song plays pattern 1, so the file is short.
    let (bytes, pcm) = with_orders(2, 2, &[(1, 1)]);
    for cut in [1024, 2048] {
        let short = &bytes[..bytes.len() - cut];
        assert!(
            matches!(decode(short), Err(DecodeError::Truncated { .. })),
            "decode must refuse a {cut}-byte cut"
        );

        let (module, truncation) = decode_truncated(short).expect("decode_truncated");
        assert_eq!(module.patterns.len(), 2, "{cut}-byte cut");
        assert_eq!(
            module.samples[0].data[..],
            pcm[..3000 - cut],
            "{cut}-byte cut"
        );
        assert_eq!(truncation.missing_bytes(), cut);
        assert_eq!(
            encode_truncated(&module, &truncation).expect("encode"),
            short,
            "{cut}-byte cut"
        );
    }
}

#[test]
fn encode_truncated_refuses_a_song_that_plays_a_missing_pattern() {
    let (bytes, _) = with_orders(2, 2, &[(1, 1)]);
    let short = &bytes[..bytes.len() - 100];
    let (mut module, truncation) = decode_truncated(short).expect("decode_truncated");
    module.patterns.pop();
    assert_eq!(
        encode_truncated(&module, &truncation),
        Err(EncodeError::MissingPattern {
            position: 1,
            pattern: 1
        })
    );
}
