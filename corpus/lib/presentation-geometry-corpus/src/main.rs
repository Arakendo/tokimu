use std::{process::ExitCode, time::Instant};

use presentation_geometry_corpus::{
    all_cases, bless_case, compare_case, find_case, run_case, run_generated_tessellation_batch,
    write_cgm_artifacts, write_glyph_artifacts, write_svg_artifacts, write_synthetic_svg_artifacts,
    write_w3c_artifacts, CaseReport, CorpusCase, GeneratedTessellationBatchMode,
    GeneratedTessellationBatchObservation,
};

fn main() -> ExitCode {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    if arguments.first().is_some_and(|argument| argument == "list") {
        for case in all_cases() {
            println!("{}", case.id());
        }
        return ExitCode::SUCCESS;
    }

    if arguments.len() == 1 && (arguments[0] == "compare-all" || arguments[0] == "bless-all") {
        let bless = arguments[0] == "bless-all";
        let mut failed = 0;
        for case in all_cases() {
            let result = if bless {
                bless_case(*case).map(|path| format!("blessed {}", path.display()))
            } else {
                compare_case(*case).map(|()| format!("golden match {}", case.id()))
            };
            match result {
                Ok(message) => println!("{message}"),
                Err(error) => {
                    eprintln!("{error}");
                    failed += 1;
                }
            }
        }
        return if failed == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }

    if arguments.len() == 2 {
        let command = &arguments[0];
        let id = &arguments[1];
        if command == "bless" || command == "compare" {
            let Some(case) = find_case(id) else {
                eprintln!("unknown corpus case: {id}");
                return ExitCode::from(2);
            };
            let result = if command == "bless" {
                bless_case(case).map(|path| format!("blessed {}", path.display()))
            } else {
                compare_case(case).map(|()| format!("golden match {id}"))
            };
            match result {
                Ok(message) => {
                    println!("{message}");
                    return ExitCode::SUCCESS;
                }
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(1);
                }
            }
        }
    }

    if arguments
        .first()
        .is_some_and(|argument| argument == "execution-baseline")
        && arguments.len() <= 2
    {
        let seed = match arguments.get(1) {
            Some(seed) => match seed.parse::<u64>() {
                Ok(seed) => seed,
                Err(_) => {
                    eprintln!("invalid execution-baseline seed: {seed}");
                    return ExitCode::from(2);
                }
            },
            None => 42,
        };
        return run_execution_baseline(seed);
    }

    if arguments.len() == 3 && arguments[0] == "generate" {
        let Ok(seed) = arguments[1].parse::<u64>() else {
            eprintln!("invalid generation seed: {}", arguments[1]);
            return ExitCode::from(2);
        };
        let Ok(count) = arguments[2].parse::<usize>() else {
            eprintln!("invalid generation count: {}", arguments[2]);
            return ExitCode::from(2);
        };
        if !(1..=1_000).contains(&count) {
            eprintln!("generation count must be between 1 and 1000");
            return ExitCode::from(2);
        }
        let observation = match run_generated_tessellation_batch(
            seed,
            count,
            GeneratedTessellationBatchMode::DecomposedSequential,
        ) {
            Ok(observation) => observation,
            Err(error) => {
                eprintln!("generated batch failed: {error}");
                return ExitCode::from(1);
            }
        };
        for result in &observation.outcome.results {
            print_report(&result.report);
        }
        let failed = observation.outcome.failed();
        println!("generated summary: count={count} failed={failed} seed={seed}");
        return if failed == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(1)
        };
    }

    let cases = match arguments.as_slice() {
        [] => all_cases().to_vec(),
        [command, prefix] if command == "run-prefix" => {
            let cases = cases_with_prefix(prefix);
            if cases.is_empty() {
                eprintln!("no corpus cases match prefix: {prefix}");
                return ExitCode::from(2);
            }
            cases
        }
        [command, id] if command == "run" => match find_case(id) {
            Some(case) => vec![case],
            None => {
                eprintln!("unknown corpus case: {id}");
                return ExitCode::from(2);
            }
        },
        [id] => match find_case(id) {
            Some(case) => vec![case],
            None => {
                eprintln!("unknown corpus case: {id}");
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!(
                "usage: presentation-geometry-corpus [list|run <case-id>|run-prefix <case-prefix>|compare <case-id>|bless <case-id>|<case-id>]\n       presentation-geometry-corpus [compare-all|bless-all]\n       presentation-geometry-corpus generate <seed> <count>\n       presentation-geometry-corpus execution-baseline [seed]"
            );
            return ExitCode::from(2);
        }
    };

    let total = cases.len();
    let mut passed = 0;
    let started = Instant::now();
    for case in cases {
        let report = run_case(case);
        print_report(&report);
        if report.passed() {
            if let CorpusCase::Glyph(glyph) = case {
                match write_glyph_artifacts(glyph) {
                    Ok(path) => println!("  artifacts: {}", path.display()),
                    Err(error) => {
                        eprintln!("  artifact error: {error}");
                        return ExitCode::from(1);
                    }
                }
            }
            if let CorpusCase::W3cSvg(w3c) = case {
                match write_w3c_artifacts(w3c) {
                    Ok(path) => println!("  artifacts: {}", path.display()),
                    Err(error) => {
                        eprintln!("  artifact error: {error}");
                        return ExitCode::from(1);
                    }
                }
            }
            if let CorpusCase::Svg(svg) = case {
                match write_svg_artifacts(svg) {
                    Ok(path) => println!("  artifacts: {}", path.display()),
                    Err(error) => {
                        eprintln!("  artifact error: {error}");
                        return ExitCode::from(1);
                    }
                }
            }
            if let CorpusCase::SyntheticSvg(svg) = case {
                match write_synthetic_svg_artifacts(svg) {
                    Ok(path) => println!("  artifacts: {}", path.display()),
                    Err(error) => {
                        eprintln!("  artifact error: {error}");
                        return ExitCode::from(1);
                    }
                }
            }
            if let CorpusCase::Cgm(cgm) = case {
                match write_cgm_artifacts(cgm) {
                    Ok(path) => println!("  artifacts: {}", path.display()),
                    Err(error) => {
                        eprintln!("  artifact error: {error}");
                        return ExitCode::from(1);
                    }
                }
            }
        }
        passed += usize::from(report.passed());
    }

    println!(
        "summary: passed={passed} failed={} elapsed-ms={:.3}",
        total - passed,
        started.elapsed().as_secs_f64() * 1_000.0
    );
    if passed == total {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cases_with_prefix(prefix: &str) -> Vec<CorpusCase> {
    all_cases()
        .iter()
        .copied()
        .filter(|case| case.id().starts_with(prefix))
        .collect()
}

fn run_execution_baseline(seed: u64) -> ExitCode {
    for (class, count) in [("small", 8), ("medium", 128), ("large", 1_000)] {
        let direct = match measure_execution_baseline(
            seed,
            count,
            GeneratedTessellationBatchMode::DirectSequential,
        ) {
            Ok(observation) => observation,
            Err(error) => {
                eprintln!("execution baseline {class} direct failed: {error}");
                return ExitCode::from(1);
            }
        };
        let decomposed = match measure_execution_baseline(
            seed,
            count,
            GeneratedTessellationBatchMode::DecomposedSequential,
        ) {
            Ok(observation) => observation,
            Err(error) => {
                eprintln!("execution baseline {class} decomposed failed: {error}");
                return ExitCode::from(1);
            }
        };
        print_batch_observation(class, &direct);
        print_batch_observation(class, &decomposed);
        if direct.observation.outcome != decomposed.observation.outcome {
            eprintln!(
                "execution baseline {class} semantic mismatch: direct={} decomposed={}",
                direct.observation.outcome.semantic_fingerprint,
                decomposed.observation.outcome.semantic_fingerprint
            );
            return ExitCode::from(1);
        }
        println!(
            "execution baseline equivalence: class={class}; count={count}; seed={seed}; fingerprint={}; diagnostic-association=identical; merge-order=requested-work-id; status=passed",
            direct.observation.outcome.semantic_fingerprint
        );
    }
    ExitCode::SUCCESS
}

const BASELINE_SAMPLES: usize = 7;

struct BatchTimingSummary {
    observation: GeneratedTessellationBatchObservation,
    setup_ns: u128,
    work_ns: u128,
    merge_ns: u128,
    total_ns: u128,
}

fn measure_execution_baseline(
    seed: u64,
    count: usize,
    mode: GeneratedTessellationBatchMode,
) -> Result<BatchTimingSummary, String> {
    let _warmup = run_generated_tessellation_batch(seed, count, mode)?;
    let mut observations = (0..BASELINE_SAMPLES)
        .map(|_| run_generated_tessellation_batch(seed, count, mode))
        .collect::<Result<Vec<_>, _>>()?;
    let expected = &observations[0].outcome;
    if observations
        .iter()
        .skip(1)
        .any(|observation| observation.outcome != *expected)
    {
        return Err(format!(
            "{} repeated samples produced different semantic outcomes",
            mode.name()
        ));
    }

    let median = |mut values: Vec<u128>| {
        values.sort_unstable();
        values[values.len() / 2]
    };
    let setup_ns = median(
        observations
            .iter()
            .map(|observation| observation.setup_ns)
            .collect(),
    );
    let work_ns = median(
        observations
            .iter()
            .map(|observation| observation.work_ns)
            .collect(),
    );
    let merge_ns = median(
        observations
            .iter()
            .map(|observation| observation.merge_ns)
            .collect(),
    );
    let total_ns = median(
        observations
            .iter()
            .map(|observation| observation.total_ns)
            .collect(),
    );
    Ok(BatchTimingSummary {
        observation: observations.remove(0),
        setup_ns,
        work_ns,
        merge_ns,
        total_ns,
    })
}

fn print_batch_observation(class: &str, summary: &BatchTimingSummary) {
    let nanos_to_ms = |nanos: u128| nanos as f64 / 1_000_000.0;
    let observation = &summary.observation;
    println!(
        "execution baseline: class={class}; mode={}; build={}; warmups=1; samples={BASELINE_SAMPLES}; statistic=median-per-stage; seed={}; requested={}; passed={}; failed={}; setup-ms={:.3}; work-ms={:.3}; merge-ms={:.3}; total-ms={:.3}; work-bytes-lower-bound={}; result-bytes-lower-bound={}; input-clones={}; result-clones={}; failure-policy=retain-attributed-result; cancellation=not-applicable-synchronous; fingerprint={}; authority=corpus-private-sequential-observation-not-performance-guarantee",
        observation.mode.name(),
        if cfg!(debug_assertions) { "debug" } else { "release" },
        observation.outcome.seed,
        observation.outcome.requested,
        observation.outcome.passed(),
        observation.outcome.failed(),
        nanos_to_ms(summary.setup_ns),
        nanos_to_ms(summary.work_ns),
        nanos_to_ms(summary.merge_ns),
        nanos_to_ms(summary.total_ns),
        observation.work_bytes_lower_bound,
        observation.result_bytes_lower_bound,
        observation.input_clones,
        observation.result_clones,
        observation.outcome.semantic_fingerprint,
    );
}

fn print_report(report: &CaseReport) {
    println!("case {} producer={}", report.id, report.producer);
    println!(
        "  selected stages: {}",
        report
            .selected_stages
            .iter()
            .map(|stage| stage.name())
            .collect::<Vec<_>>()
            .join(" -> ")
    );
    for stage in &report.stages {
        println!(
            "  {}: {} {}",
            stage.stage.name(),
            stage.status.name(),
            stage.summary
        );
    }
    for diagnostic in &report.diagnostics {
        println!("  diagnostic: {diagnostic}");
    }
}

#[cfg(test)]
mod tests {
    use super::cases_with_prefix;

    #[test]
    fn cgm_prefix_selects_only_registered_cgm_cases() {
        let cases = cases_with_prefix("cgm/");

        assert_eq!(cases.len(), 69);
        assert!(cases.iter().all(|case| case.id().starts_with("cgm/")));
    }

    #[test]
    fn unknown_prefix_selects_no_cases() {
        assert!(cases_with_prefix("not-a-registered-producer/").is_empty());
    }
}
