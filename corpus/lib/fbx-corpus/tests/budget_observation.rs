use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::{Duration, Instant},
};

use fbx_corpus::{decode_ascii_fbx_file, decode_binary_fbx_file, FbxLimits};

const MAX_SELECTED_ARTIFACT_BYTES: u64 = 2_097_152;
const MAX_DECODE_ALLOCATION_REQUESTS: u64 = 80_000;
const MAX_DECODE_REQUESTED_BYTES: u64 = 33_554_432;
const MAX_DEBUG_DECODE_ELAPSED: Duration = Duration::from_secs(30);

static MEASURING: AtomicBool = AtomicBool::new(false);
static ALLOCATION_REQUESTS: AtomicU64 = AtomicU64::new(0);
static REQUESTED_BYTES: AtomicU64 = AtomicU64::new(0);

struct ObservedAllocator;

unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        observe_request(layout.size());
        // SAFETY: delegation preserves the caller's allocation contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        observe_request(layout.size());
        // SAFETY: delegation preserves the caller's allocation contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: delegation uses the same allocator that created the block.
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        observe_request(new_size);
        // SAFETY: delegation preserves the caller's reallocation contract.
        unsafe { System.realloc(pointer, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: ObservedAllocator = ObservedAllocator;

fn observe_request(bytes: usize) {
    if MEASURING.load(Ordering::Relaxed) {
        ALLOCATION_REQUESTS.fetch_add(1, Ordering::Relaxed);
        REQUESTED_BYTES.fetch_add(bytes as u64, Ordering::Relaxed);
    }
}

#[derive(Clone, Debug)]
struct SelectedSource {
    path: PathBuf,
    encoding: String,
}

#[test]
fn selected_decode_stays_within_corpus_local_resource_ceilings() {
    let root = fixture_root();
    let selected_sources = selected_sources(&root);
    let artifact_bytes = selected_sources
        .iter()
        .map(|source| {
            std::fs::metadata(&source.path)
                .unwrap_or_else(|error| panic!("{}: {error}", source.path.display()))
                .len()
        })
        .sum::<u64>();
    assert!(
        artifact_bytes <= MAX_SELECTED_ARTIFACT_BYTES,
        "selected fixture artifacts use {artifact_bytes} bytes; ceiling is {MAX_SELECTED_ARTIFACT_BYTES}"
    );

    ALLOCATION_REQUESTS.store(0, Ordering::Relaxed);
    REQUESTED_BYTES.store(0, Ordering::Relaxed);
    MEASURING.store(true, Ordering::Relaxed);
    let started = Instant::now();
    let mut accepted = 0_u32;
    let mut rejected = 0_u32;

    for source in &selected_sources {
        let accepted_source = match source.encoding.as_str() {
            "ascii" => decode_ascii_fbx_file(&source.path, FbxLimits::default())
                .map(black_box)
                .is_ok(),
            "binary" => decode_binary_fbx_file(&source.path, FbxLimits::default())
                .map(black_box)
                .is_ok(),
            encoding => panic!("unsupported selected encoding {encoding}"),
        };
        if accepted_source {
            accepted += 1;
        } else {
            rejected += 1;
        }
    }

    let elapsed = started.elapsed();
    MEASURING.store(false, Ordering::Relaxed);
    let allocation_requests = ALLOCATION_REQUESTS.load(Ordering::Relaxed);
    let requested_bytes = REQUESTED_BYTES.load(Ordering::Relaxed);

    println!(
        "FBX corpus budget observation: sources={}; accepted={accepted}; rejected={rejected}; artifact-bytes={artifact_bytes}; decode-allocation-requests={allocation_requests}; decode-requested-bytes={requested_bytes}; decode-elapsed-ms={:.3}; authority=corpus-local-regression-ceilings-not-portable-performance-guarantee",
        selected_sources.len(),
        elapsed.as_secs_f64() * 1_000.0
    );

    assert_eq!(accepted + rejected, selected_sources.len() as u32);
    assert!(
        allocation_requests <= MAX_DECODE_ALLOCATION_REQUESTS,
        "decode made {allocation_requests} allocation requests; ceiling is {MAX_DECODE_ALLOCATION_REQUESTS}"
    );
    assert!(
        requested_bytes <= MAX_DECODE_REQUESTED_BYTES,
        "decode requested {requested_bytes} bytes; ceiling is {MAX_DECODE_REQUESTED_BYTES}"
    );
    assert!(
        elapsed <= MAX_DEBUG_DECODE_ELAPSED,
        "selected decode took {elapsed:?}; ceiling is {MAX_DEBUG_DECODE_ELAPSED:?}"
    );
}

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join("third-party/fixtures/fbx-corpus")
}

fn selected_sources(root: &Path) -> Vec<SelectedSource> {
    let manifest_path = root.join("selected/selection-v1.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|error| panic!("{}: {error}", manifest_path.display()));
    let mut sources = Vec::new();
    let mut source = None;
    let mut encoding = None;

    for line in manifest.lines().chain(["[[case]]"]) {
        if line == "[[case]]" {
            if let (Some(source), Some(encoding)) = (source.take(), encoding.take()) {
                sources.push(SelectedSource {
                    path: root.join("upstream").join(source),
                    encoding,
                });
            }
            continue;
        }
        if let Some(value) = quoted_value(line, "source") {
            source = Some(value);
        } else if let Some(value) = quoted_value(line, "encoding") {
            encoding = Some(value);
        }
    }
    sources
}

fn quoted_value(line: &str, key: &str) -> Option<String> {
    line.strip_prefix(&format!("{key} = \""))
        .and_then(|value| value.strip_suffix('"'))
        .map(str::to_owned)
}
