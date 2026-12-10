#![no_main]

#[macro_use]
#[path = "../common.rs"]
mod common;
#[path = "../args.rs"]
mod args;

use format198x_commodore_amiga_mod as modf;
use libfuzzer_sys::arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((reparse, rest)) = args::split(data) else {
        return;
    };
    if reparse {
        if let Ok(module) = tap!(modf::decode(rest)) {
            probe!((module.title(), module.channels(), module.orders().len()));
            // Documented (write.rs module doc): encode is the exact inverse of decode.
            assert_eq!(
                modf::encode(&module).as_deref(),
                Ok(rest),
                "decode then encode changed the file"
            );
        }
        if let Ok((module, truncation)) = tap!(modf::decode_truncated(rest)) {
            probe!((truncation.missing_bytes(), truncation.is_truncated()));
            // Documented (truncated.rs): encode_truncated writes a truncated file back byte for byte.
            assert_eq!(
                modf::encode_truncated(&module, &truncation).as_deref(),
                Ok(rest),
                "decode_truncated then encode_truncated changed the file"
            );
        }
        return;
    }
    let mut u = Unstructured::new(rest);
    let samples: [modf::Sample; modf::NUM_SAMPLES] = core::array::from_fn(|i| {
        let size = if i < 4 {
            args::len(&mut u, 300)
        } else {
            args::len(&mut u, 8)
        };
        let mut data = args::payload(&mut u, size);
        if args::len(&mut u, 12) != 0 {
            data.truncate(data.len() & !1);
        }
        modf::Sample {
            name_bytes: args::array(&mut u),
            data,
            volume: args::num(&mut u),
            finetune_byte: args::num(&mut u),
            repeat_start_words: args::num(&mut u),
            repeat_length_words: args::num(&mut u),
        }
    });
    let pattern_count = args::len(&mut u, 3);
    let patterns: Vec<_> = (0..pattern_count)
        .map(|_| {
            core::array::from_fn(|_| {
                core::array::from_fn(|_| {
                    let wild = args::len(&mut u, 30) == 0;
                    modf::Note {
                        sample: args::num::<u8>(&mut u) & 0x1F,
                        period: if wild {
                            args::num(&mut u)
                        } else {
                            args::num::<u16>(&mut u) & 0xFFF
                        },
                        effect: if wild {
                            args::num(&mut u)
                        } else {
                            args::num::<u8>(&mut u) & 0xF
                        },
                        param: args::num(&mut u),
                    }
                })
            })
        })
        .collect();
    let mut order_table: [u8; modf::ORDER_TABLE_LEN] = args::array(&mut u);
    for o in &mut order_table {
        if args::len(&mut u, 9) != 0 {
            *o %= pattern_count.max(1) as u8;
        }
    }
    let magic = if args::len(&mut u, 9) == 0 {
        args::array(&mut u)
    } else {
        *modf::MAGICS[args::len(&mut u, 6)]
    };
    let module = modf::Module {
        title_bytes: args::array(&mut u),
        samples,
        song_length: if args::len(&mut u, 9) == 0 {
            args::num(&mut u)
        } else {
            args::len(&mut u, 128) as u8
        },
        order_table,
        restart: args::num(&mut u),
        magic,
        patterns,
        trailing: args::payload(&mut u, 40),
    };
    probe!((module.title(), module.channels(), module.orders().len()));
    for s in &module.samples {
        probe!((
            s.name(),
            s.finetune(),
            s.loop_start(),
            s.is_looped(),
            s.loop_len(),
            s.data_i8().count()
        ));
    }
    if let Ok(bytes) = tap!(modf::encode(&module)) {
        // Documented (Module::trailing field doc): the surplus after the sample data must be a whole number
        // of 1024-byte units for `decode` to accept the file, but `encode` does not check it and
        // appends the bytes unchanged. So a module with any other trailing length only gets the
        // no-panic check.
        if !module.trailing.is_empty() {
            probe!(modf::decode(&bytes));
            probe!(modf::decode_truncated(&bytes));
            return;
        }
        match modf::decode(&bytes) {
            Ok(back) => {
                assert_eq!(back.title_bytes, module.title_bytes);
                assert_eq!(back.song_length, module.song_length);
                assert_eq!(back.order_table, module.order_table);
                assert_eq!(back.restart, module.restart);
                assert_eq!(back.magic, module.magic);
                for (a, b) in back.samples.iter().zip(&module.samples) {
                    assert_eq!(a.data, b.data, "sample data");
                    assert_eq!(a.name_bytes, b.name_bytes);
                    assert_eq!(
                        (
                            a.volume,
                            a.finetune_byte,
                            a.repeat_start_words,
                            a.repeat_length_words
                        ),
                        (
                            b.volume,
                            b.finetune_byte,
                            b.repeat_start_words,
                            b.repeat_length_words
                        )
                    );
                }
                // Documented: encode is decode's exact inverse, so a second trip is stable.
                assert_eq!(modf::encode(&back).as_deref(), Ok(&bytes[..]));
                assert_eq!(back.patterns, module.patterns, "patterns");
            }
            Err(e) => panic!("the crate wrote a module its own reader rejects: {e}"),
        }
    }
});
