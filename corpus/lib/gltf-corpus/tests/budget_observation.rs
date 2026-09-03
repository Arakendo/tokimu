use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::{Duration, Instant},
};

use gltf_corpus::{decode_glb_file, decode_gltf_file};

const MAX_SELECTED_ARTIFACT_BYTES: u64 = 1_048_576;
const MAX_DECODE_ALLOCATION_REQUESTS: u64 = 10_000;
const MAX_DECODE_REQUESTED_BYTES: u64 = 4_194_304;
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

#[test]
fn selected_decode_stays_within_corpus_local_resource_ceilings() {
    let root = fixture_root();
    let artifact_bytes = directory_bytes(&root.join("upstream"));
    let selected_sources = selected_sources(&root);
    assert!(
        artifact_bytes <= MAX_SELECTED_ARTIFACT_BYTES,
        "selected fixture artifacts use {artifact_bytes} bytes; ceiling is {MAX_SELECTED_ARTIFACT_BYTES}"
    );

    ALLOCATION_REQUESTS.store(0, Ordering::Relaxed);
    REQUESTED_BYTES.store(0, Ordering::Relaxed);
    MEASURING.store(true, Ordering::Relaxed);
    let started = Instant::now();

    for path in &selected_sources {
        let model = if path.extension().and_then(|value| value.to_str()) == Some("glb") {
            decode_glb_file(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        } else {
            decode_gltf_file(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        };
        black_box(model);
    }

    let elapsed = started.elapsed();
    MEASURING.store(false, Ordering::Relaxed);
    let allocation_requests = ALLOCATION_REQUESTS.load(Ordering::Relaxed);
    let requested_bytes = REQUESTED_BYTES.load(Ordering::Relaxed);

    println!(
        "glTF corpus budget observation: variants={}; artifact-bytes={artifact_bytes}; decode-allocation-requests={allocation_requests}; decode-requested-bytes={requested_bytes}; decode-elapsed-ms={:.3}; authority=corpus-local-regression-ceilings-not-portable-performance-guarantee",
        selected_sources.len(),
        elapsed.as_secs_f64() * 1_000.0
    );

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
        .join("third-party/fixtures/khronos-gltf-sample-assets")
}

fn directory_bytes(root: &Path) -> u64 {
    std::fs::read_dir(root)
        .unwrap_or_else(|error| panic!("{}: {error}", root.display()))
        .map(|entry| entry.expect("fixture directory entry"))
        .map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                directory_bytes(&path)
            } else {
                entry.metadata().expect("fixture metadata").len()
            }
        })
        .sum()
}

fn selected_sources(root: &Path) -> Vec<PathBuf> {
    ["selection-v1.toml", "expansion-v1.toml"]
        .into_iter()
        .flat_map(|manifest| {
            let path = root.join("selected").join(manifest);
            std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
                .lines()
                .filter_map(|line| {
                    line.strip_prefix("source = \"")
                        .and_then(|source| source.strip_suffix('"'))
                        .map(|source| root.join("upstream").join(source))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}
