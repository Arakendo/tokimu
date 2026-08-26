use std::{fs, panic::catch_unwind, path::PathBuf};

use fbx_corpus::{decode_ascii_fbx, decode_binary_fbx, FbxLimits};

const SAMPLE_COUNT: usize = 256;

#[test]
fn selected_binary_decoder_rejects_or_decodes_bounded_mutations_without_panicking() {
    exercise_mutations("maya_cube_7500_binary.fbx", |bytes| {
        decode_binary_fbx(bytes, FbxLimits::default()).map(|_| ())
    });
}

#[test]
fn selected_ascii_decoder_rejects_or_decodes_bounded_mutations_without_panicking() {
    exercise_mutations("maya_cube_7500_ascii.fbx", |bytes| {
        decode_ascii_fbx(bytes, FbxLimits::default()).map(|_| ())
    });
}

fn exercise_mutations(
    fixture_name: &str,
    decode: impl Fn(&[u8]) -> fbx_corpus::FbxResult<()> + std::panic::RefUnwindSafe,
) {
    let source = fs::read(fixture(fixture_name)).expect("selected fixture bytes");
    let truncation_points = [
        0,
        1,
        source.len() / 8,
        source.len() / 4,
        source.len() / 2,
        source.len().saturating_sub(1),
    ];
    let mut exercised = 0usize;
    let mut rejected = 0usize;

    for length in truncation_points {
        let outcome = catch_unwind(|| decode(&source[..length]));
        let result = outcome.unwrap_or_else(|_| panic!("decoder panicked at truncation {length}"));
        rejected += usize::from(result.is_err());
        exercised += 1;
    }

    let stride = source.len().div_ceil(SAMPLE_COUNT).max(1);
    for offset in (0..source.len()).step_by(stride).take(SAMPLE_COUNT) {
        let mut mutated = source.clone();
        mutated[offset] ^= 0xa5;
        let outcome = catch_unwind(|| decode(&mutated));
        let result =
            outcome.unwrap_or_else(|_| panic!("decoder panicked after mutating byte {offset}"));
        rejected += usize::from(result.is_err());
        exercised += 1;
    }

    assert!(exercised >= 200, "mutation campaign unexpectedly too small");
    assert!(
        rejected > 0,
        "mutation campaign never reached a rejection path"
    );
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../third-party/fixtures/fbx-corpus/upstream/data")
        .join(name)
}
