use std::{env, path::PathBuf, process::ExitCode};

use cgm_corpus::{
    scan_s1000d_cgm_root, write_s1000d_scan_report, DecodeLimits, S1000dCgmScanError,
};
use serde::Serialize;

const DEFAULT_OUTPUT: &str = "target/cgm-corpus/s1000d/compatibility.json";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("s1000d-cgm-scan failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments = arguments(env::args_os().skip(1))?;
    let report = match scan_s1000d_cgm_root(&arguments.root, DecodeLimits::default()) {
        Ok(report) => report,
        Err(S1000dCgmScanError::RootUnavailable(_)) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&UnavailableObservation {
                    status: "not-run-local-fixtures-unavailable",
                    authority: "local-no-redistribution-compatibility-evidence-not-cgm-conformance",
                })?
            );
            return Ok(());
        }
        Err(error) => return Err(Box::new(error)),
    };
    write_s1000d_scan_report(&report, &arguments.output)?;
    println!(
        "status=complete; files={}; unique-contents={}; decoded={}; rejected={}; lowerable-files={}; output={}",
        report.summary.files,
        report.summary.unique_contents,
        report.summary.decoded,
        report.summary.rejected,
        report.summary.files_with_lowerable_primitives,
        arguments.output.display()
    );
    Ok(())
}

struct Arguments {
    root: PathBuf,
    output: PathBuf,
}

fn arguments(values: impl Iterator<Item = std::ffi::OsString>) -> Result<Arguments, String> {
    let mut root = None;
    let mut output = PathBuf::from(DEFAULT_OUTPUT);
    let mut values = values;
    while let Some(argument) = values.next() {
        match argument.to_str() {
            Some("--root") => {
                root = Some(PathBuf::from(
                    values
                        .next()
                        .ok_or_else(|| "--root requires a path".to_owned())?,
                ));
            }
            Some("--output") => {
                output = PathBuf::from(
                    values
                        .next()
                        .ok_or_else(|| "--output requires a path".to_owned())?,
                );
            }
            Some("--help") | Some("-h") => {
                return Err(format!(
                    "usage: s1000d-cgm-scan --root <local-root> [--output <report.json>]\ndefault output: {DEFAULT_OUTPUT}"
                ));
            }
            Some(other) => return Err(format!("unknown argument: {other}")),
            None => return Err("arguments must be valid Unicode switches".to_owned()),
        }
    }
    Ok(Arguments {
        root: root.ok_or_else(|| "--root is required".to_owned())?,
        output,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UnavailableObservation {
    status: &'static str,
    authority: &'static str,
}
