use std::{
    env, fs,
    path::{Path, PathBuf},
};

use raster_image_corpus::{decode_jpeg, inspect_jpeg, DecodeLimits};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JpegRecord {
    relative_path: String,
    source_bytes: usize,
    inspection: Option<raster_image_corpus::JpegInspection>,
    inspection_error: Option<String>,
    decode_status: &'static str,
    decode_error: Option<String>,
    decoded: Option<raster_image_corpus::DecodedImageArtifact>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JpegScan {
    schema: &'static str,
    status: &'static str,
    files: usize,
    decoded: usize,
    rejected: usize,
    records: Vec<JpegRecord>,
    authority: &'static str,
}

fn main() -> Result<(), String> {
    let (root, output) = arguments(env::args().skip(1))?;
    let root = fs::canonicalize(&root)
        .map_err(|error| format!("could not resolve JPEG root {}: {error}", root.display()))?;
    let mut files = Vec::new();
    visit(&root, &mut files)?;
    files.retain(|path| {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("jpg") || extension.eq_ignore_ascii_case("jpeg")
            })
    });
    files.sort_by_key(|path| relative_path(&root, path));

    let limits = DecodeLimits {
        max_source_bytes: 64 * 1024 * 1024,
        max_width: 16_384,
        max_height: 16_384,
        max_decoded_bytes: 256 * 1024 * 1024,
    };
    let mut records = Vec::with_capacity(files.len());
    for path in files {
        let bytes = fs::read(&path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        let inspection_result = inspect_jpeg(&bytes, limits);
        let (inspection, inspection_error) = match inspection_result {
            Ok(inspection) => (Some(inspection), None),
            Err(error) => (None, Some(error.to_string())),
        };
        let (decode_status, decode_error, decoded) = match decode_jpeg(&bytes, limits) {
            Ok(image) => (
                "complete",
                None,
                Some(image.artifact().map_err(|error| error.to_string())?),
            ),
            Err(error) => ("rejected", Some(error.to_string()), None),
        };
        records.push(JpegRecord {
            relative_path: relative_path(&root, &path),
            source_bytes: bytes.len(),
            inspection,
            inspection_error,
            decode_status,
            decode_error,
            decoded,
        });
    }
    let decoded = records
        .iter()
        .filter(|record| record.decode_status == "complete")
        .count();
    let scan = JpegScan {
        schema: "raster-image-corpus-local-jpeg-scan-v1",
        status: "complete",
        files: records.len(),
        decoded,
        rejected: records.len() - decoded,
        records,
        authority: "local-corpus-profile-inventory-not-product-admission-or-pixel-conformance",
    };
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("could not create {}: {error}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(&scan)
        .map_err(|error| format!("could not serialize JPEG scan: {error}"))?;
    fs::write(&output, format!("{json}\n"))
        .map_err(|error| format!("could not write {}: {error}", output.display()))?;
    println!(
        "status=complete; files={}; decoded={}; rejected={}; output={}",
        scan.files,
        scan.decoded,
        scan.rejected,
        output.display()
    );
    Ok(())
}

fn arguments(mut args: impl Iterator<Item = String>) -> Result<(PathBuf, PathBuf), String> {
    let mut root = None;
    let mut output = PathBuf::from("target/raster-image-corpus/local-jpeg-scan.json");
    while let Some(argument) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("{argument} requires a value"))?;
        match argument.as_str() {
            "--root" => root = Some(PathBuf::from(value)),
            "--output" => output = PathBuf::from(value),
            _ => return Err(format!("unknown argument {argument}")),
        }
    }
    Ok((root.ok_or_else(|| "--root is required".to_owned())?, output))
}

fn visit(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("could not read directory {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            visit(&path, files)?;
        } else if path.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .expect("visited files remain under the scan root")
        .to_string_lossy()
        .replace('\\', "/")
}
