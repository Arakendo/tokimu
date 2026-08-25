//! Deterministic generated-polygon investigations and MVP 0 batch evidence.
//!
//! These cases intentionally remain outside the reviewed catalog. They provide
//! repeatable inputs for probing geometry and execution decomposition without
//! turning every seed into a permanent golden contract or admitting a general
//! executor API.

use std::{mem::size_of, time::Instant};

use crate::{
    cases::PATH_STAGES,
    evidence::{canonical_triangle_hash, segment_intersections},
    geometry::{format_mesh_summary, validate_mesh},
    reports::failed_stage,
    CaseReport, CorpusStage, StageReport, StageStatus,
};
use ui_tools::{tessellate_general_fill_with_rule, VectorContour, VectorFillRule, VectorPath};

pub const MAX_GENERATED_TESSELLATION_BATCH: usize = 1_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeneratedTessellationBatchMode {
    DirectSequential,
    DecomposedSequential,
}

impl GeneratedTessellationBatchMode {
    pub const fn name(self) -> &'static str {
        match self {
            Self::DirectSequential => "direct-sequential",
            Self::DecomposedSequential => "decomposed-sequential-reverse-completion",
        }
    }
}

/// One owned, deterministic corpus work item.
///
/// `ordinal` is the requested merge position. It is deliberately distinct from
/// execution order so later mechanisms cannot accidentally make completion
/// order observable.
#[derive(Clone, Debug)]
pub struct GeneratedTessellationWork {
    pub ordinal: usize,
    pub seed: u64,
    pub index: usize,
    path: VectorPath,
}

impl GeneratedTessellationWork {
    pub fn new(seed: u64, index: usize, ordinal: usize) -> Self {
        Self {
            ordinal,
            seed,
            index,
            path: generated_path(seed, index),
        }
    }

    pub fn id(&self) -> String {
        format!("generated/{}/{}", self.seed, self.index)
    }

    fn owned_bytes_lower_bound(&self) -> usize {
        size_of::<Self>()
            + self
                .path
                .contours
                .iter()
                .map(|contour| contour.points.len() * size_of::<[f32; 2]>())
                .sum::<usize>()
    }
}

/// Owned semantic evidence produced by one generated tessellation work item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedTessellationWorkResult {
    pub ordinal: usize,
    pub work_id: String,
    pub report: CaseReport,
    pub mesh_fingerprint: Option<String>,
}

impl GeneratedTessellationWorkResult {
    fn owned_bytes_lower_bound(&self) -> usize {
        let stage_bytes = self
            .report
            .stages
            .iter()
            .map(|stage| stage.summary.len())
            .sum::<usize>();
        let diagnostic_bytes = self
            .report
            .diagnostics
            .iter()
            .map(String::len)
            .sum::<usize>();
        size_of::<Self>()
            + self.work_id.len()
            + self.report.id.len()
            + self.report.producer.len()
            + stage_bytes
            + diagnostic_bytes
            + self.mesh_fingerprint.as_ref().map_or(0, String::len)
    }
}

/// Semantic batch outcome. Timing is kept outside this value so equivalence
/// does not confuse observation with meaning.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedTessellationBatchOutcome {
    pub seed: u64,
    pub requested: usize,
    pub results: Vec<GeneratedTessellationWorkResult>,
    pub semantic_fingerprint: String,
}

impl GeneratedTessellationBatchOutcome {
    pub fn passed(&self) -> usize {
        self.results
            .iter()
            .filter(|result| result.report.passed())
            .count()
    }

    pub fn failed(&self) -> usize {
        self.results.len() - self.passed()
    }
}

/// Observational measurements for one corpus-private sequential batch run.
#[derive(Clone, Debug)]
pub struct GeneratedTessellationBatchObservation {
    pub mode: GeneratedTessellationBatchMode,
    pub setup_ns: u128,
    pub work_ns: u128,
    pub merge_ns: u128,
    pub total_ns: u128,
    pub work_bytes_lower_bound: usize,
    pub result_bytes_lower_bound: usize,
    pub input_clones: usize,
    pub result_clones: usize,
    pub outcome: GeneratedTessellationBatchOutcome,
}

/// Runs one deterministic generated polygon without adding it to the reviewed
/// case list. Generated cases are investigation inputs, not golden contracts.
pub fn run_generated_case(seed: u64, index: usize) -> CaseReport {
    execute_generated_tessellation_work(GeneratedTessellationWork::new(seed, index, 0)).report
}

/// Runs a bounded sequential MVP 0 batch.
///
/// The decomposed control materializes all work first, executes it in reverse
/// order, and then merges by stable ordinal. This is not parallel execution;
/// it proves that semantic association and commit do not depend on completion
/// order before threads are introduced.
pub fn run_generated_tessellation_batch(
    seed: u64,
    count: usize,
    mode: GeneratedTessellationBatchMode,
) -> Result<GeneratedTessellationBatchObservation, String> {
    if !(1..=MAX_GENERATED_TESSELLATION_BATCH).contains(&count) {
        return Err(format!(
            "generated tessellation batch count must be between 1 and {MAX_GENERATED_TESSELLATION_BATCH}"
        ));
    }

    let total_started = Instant::now();
    let setup_started = Instant::now();
    let work = (0..count)
        .map(|index| GeneratedTessellationWork::new(seed, index, index))
        .collect::<Vec<_>>();
    let work_bytes_lower_bound = work
        .iter()
        .map(GeneratedTessellationWork::owned_bytes_lower_bound)
        .sum();
    let setup_ns = setup_started.elapsed().as_nanos();

    let work_started = Instant::now();
    let results = match mode {
        GeneratedTessellationBatchMode::DirectSequential => work
            .into_iter()
            .map(execute_generated_tessellation_work)
            .collect(),
        GeneratedTessellationBatchMode::DecomposedSequential => work
            .into_iter()
            .rev()
            .map(execute_generated_tessellation_work)
            .collect(),
    };
    let work_ns = work_started.elapsed().as_nanos();

    let merge_started = Instant::now();
    let outcome = merge_generated_tessellation_results(seed, count, results)?;
    let result_bytes_lower_bound = outcome
        .results
        .iter()
        .map(GeneratedTessellationWorkResult::owned_bytes_lower_bound)
        .sum();
    let merge_ns = merge_started.elapsed().as_nanos();

    Ok(GeneratedTessellationBatchObservation {
        mode,
        setup_ns,
        work_ns,
        merge_ns,
        total_ns: total_started.elapsed().as_nanos(),
        work_bytes_lower_bound,
        result_bytes_lower_bound,
        input_clones: 0,
        result_clones: 0,
        outcome,
    })
}

fn execute_generated_tessellation_work(
    work: GeneratedTessellationWork,
) -> GeneratedTessellationWorkResult {
    let work_id = work.id();
    let intersections = segment_intersections(&work.path);
    let mut report = CaseReport {
        id: work_id.clone(),
        producer: "generated/seeded-polygon".to_owned(),
        selected_stages: PATH_STAGES.to_vec(),
        stages: vec![StageReport {
            stage: CorpusStage::Source,
            status: StageStatus::Ready,
            summary: format!(
                "seed={} index={} contours={} points={}",
                work.seed,
                work.index,
                work.path.contours.len(),
                work.path
                    .contours
                    .iter()
                    .map(|contour| contour.points.len())
                    .sum::<usize>()
            ),
        }],
        diagnostics: Vec::new(),
    };

    if !intersections.is_empty() {
        let message = format!(
            "generated polygon has {} self-intersection(s)",
            intersections.len()
        );
        report
            .stages
            .push(failed_stage(CorpusStage::Vector, &message));
        report.diagnostics.push(message);
        return GeneratedTessellationWorkResult {
            ordinal: work.ordinal,
            work_id,
            report,
            mesh_fingerprint: None,
        };
    }

    report.stages.push(StageReport {
        stage: CorpusStage::Vector,
        status: StageStatus::Ready,
        summary: format!(
            "finite={} intersections={}",
            work.path.is_finite(),
            intersections.len()
        ),
    });
    let mesh_fingerprint =
        match tessellate_general_fill_with_rule(&work.path, VectorFillRule::EvenOdd) {
            Ok(triangles) => {
                let validation = validate_mesh(&triangles);
                if validation.finite && validation.complete_triangles {
                    report.stages.push(StageReport {
                        stage: CorpusStage::Mesh,
                        status: StageStatus::Ready,
                        summary: format_mesh_summary(&validation),
                    });
                    Some(canonical_triangle_hash(&triangles))
                } else {
                    let message = format!(
                        "generated mesh validation failed: {}",
                        format_mesh_summary(&validation)
                    );
                    report
                        .stages
                        .push(failed_stage(CorpusStage::Mesh, &message));
                    report.diagnostics.push(message);
                    None
                }
            }
            Err(error) => {
                report.stages.push(failed_stage(CorpusStage::Mesh, &error));
                report
                    .diagnostics
                    .push(format!("generated mesh tessellation failed: {error}"));
                None
            }
        };

    GeneratedTessellationWorkResult {
        ordinal: work.ordinal,
        work_id,
        report,
        mesh_fingerprint,
    }
}

fn merge_generated_tessellation_results(
    seed: u64,
    requested: usize,
    mut results: Vec<GeneratedTessellationWorkResult>,
) -> Result<GeneratedTessellationBatchOutcome, String> {
    if results.len() != requested {
        return Err(format!(
            "generated tessellation merge expected {requested} results but received {}",
            results.len()
        ));
    }
    results.sort_by_key(|result| result.ordinal);
    for (expected, result) in results.iter().enumerate() {
        if result.ordinal != expected {
            return Err(format!(
                "generated tessellation merge expected ordinal {expected} but received {} for {}",
                result.ordinal, result.work_id
            ));
        }
    }
    let semantic_fingerprint = batch_semantic_fingerprint(&results);
    Ok(GeneratedTessellationBatchOutcome {
        seed,
        requested,
        results,
        semantic_fingerprint,
    })
}

fn batch_semantic_fingerprint(results: &[GeneratedTessellationWorkResult]) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    for result in results {
        hash_record(&mut hash, result.work_id.as_bytes());
        hash_record(&mut hash, &(result.ordinal as u64).to_le_bytes());
        hash_record(
            &mut hash,
            result
                .mesh_fingerprint
                .as_deref()
                .unwrap_or("no-mesh")
                .as_bytes(),
        );
        for stage in &result.report.stages {
            hash_record(&mut hash, stage.stage.name().as_bytes());
            hash_record(&mut hash, stage.status.name().as_bytes());
            hash_record(&mut hash, stage.summary.as_bytes());
        }
        for diagnostic in &result.report.diagnostics {
            hash_record(&mut hash, diagnostic.as_bytes());
        }
    }
    format!("fnv1a64:{hash:016x}")
}

fn hash_record(hash: &mut u64, bytes: &[u8]) {
    for byte in (bytes.len() as u64)
        .to_le_bytes()
        .into_iter()
        .chain(bytes.iter().copied())
    {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}

fn generated_path(seed: u64, index: usize) -> VectorPath {
    let mut state = seed
        .wrapping_add((index as u64).wrapping_mul(0x9e3779b97f4a7c15))
        .max(1);
    let point_count = 5 + (next_random(&mut state) % 4) as usize;
    let mut points = Vec::with_capacity(point_count);
    for point_index in 0..point_count {
        let angle = std::f32::consts::TAU * point_index as f32 / point_count as f32;
        let radius = 0.28 + next_unit(&mut state) * 0.16;
        points.push([0.5 + angle.cos() * radius, 0.5 + angle.sin() * radius]);
    }
    VectorPath::new(vec![VectorContour::new(points, true)])
}

fn next_random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn next_unit(state: &mut u64) -> f32 {
    (next_random(state) as f64 / u64::MAX as f64) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_rejects_missing_or_duplicate_ordinals() {
        let result = execute_generated_tessellation_work(GeneratedTessellationWork::new(42, 0, 0));
        assert!(merge_generated_tessellation_results(42, 2, vec![result.clone()]).is_err());
        assert!(merge_generated_tessellation_results(42, 2, vec![result.clone(), result]).is_err());
    }

    #[test]
    fn failed_work_remains_attributed_and_prevents_silent_partial_success() {
        let work = GeneratedTessellationWork {
            ordinal: 0,
            seed: 42,
            index: 99,
            path: VectorPath::new(vec![VectorContour::new(
                vec![[0.0, 0.0], [1.0, 1.0], [0.0, 1.0], [1.0, 0.0]],
                true,
            )]),
        };
        let result = execute_generated_tessellation_work(work);
        assert!(!result.report.passed());
        assert_eq!(result.work_id, "generated/42/99");
        assert!(result.mesh_fingerprint.is_none());

        let outcome = merge_generated_tessellation_results(42, 1, vec![result])
            .expect("merge attributed failure");
        assert_eq!(outcome.passed(), 0);
        assert_eq!(outcome.failed(), 1);
        assert_eq!(outcome.results[0].ordinal, 0);
        assert!(!outcome.results[0].report.diagnostics.is_empty());
    }
}
