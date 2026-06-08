use serde::{Deserialize, Serialize};

use crate::spec::{MachineSpec, RewardLabel};

pub mod formal_ab;
pub mod letterworld;
mod machines;
pub mod officeworld;
pub mod puckworld_dense;
pub mod puckworld_sparse;
pub mod warehouse_context_free;
pub mod warehouse_context_sensitive;
pub mod warehouse_regular;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    Train,
    Validation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceCase {
    pub name: String,
    pub split: Split,
    pub category: String,
    pub events: Vec<String>,
    pub expect_accept: bool,
    pub expect_fail: bool,
    pub expected_rewards: Vec<RewardLabel>,
}

#[derive(Debug, Clone)]
pub struct Benchmark {
    pub id: &'static str,
    pub description: &'static str,
    pub oracle: fn() -> MachineSpec,
    pub cases: fn(Split) -> Vec<TraceCase>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseScore {
    pub name: String,
    pub passed: bool,
    pub points: f64,
    pub possible: f64,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreSummary {
    pub benchmark: String,
    pub score: f64,
    pub max_score: f64,
    pub passed_cases: usize,
    pub total_cases: usize,
    pub case_scores: Vec<CaseScore>,
}

impl Benchmark {
    pub fn score(&self, machine: &MachineSpec, split: Split) -> ScoreSummary {
        let cases = (self.cases)(split);
        let mut score = 0.0;
        let mut max_score = 0.0;
        let mut passed_cases = 0;
        let mut case_scores = Vec::with_capacity(cases.len());

        for case in cases {
            let result = machine.run(&case.events);
            let mut points = 0.0;
            let mut possible = 0.0;
            let mut notes = Vec::new();

            possible += 6.0;
            if result.accepted == case.expect_accept {
                points += 6.0;
            } else {
                notes.push(format!(
                    "acceptance mismatch: expected {}, got {}",
                    case.expect_accept, result.accepted
                ));
            }

            possible += 4.0;
            if result.failed == case.expect_fail {
                points += 4.0;
            } else {
                notes.push(format!(
                    "failure mismatch: expected {}, got {}",
                    case.expect_fail, result.failed
                ));
            }

            possible += 2.0;
            if !result.early_terminal {
                points += 2.0;
            } else {
                notes.push("terminal transition occurred before trace end".to_string());
            }

            possible += 3.0;
            if result.undefined_transitions == 0 {
                points += 3.0;
            } else {
                notes.push(format!(
                    "undefined observed transitions: {}",
                    result.undefined_transitions
                ));
            }

            possible += 3.0;
            if result.counter_underflows == 0 {
                points += 3.0;
            } else {
                notes.push(format!("counter underflows: {}", result.counter_underflows));
            }

            possible += case.expected_rewards.len() as f64;
            for (idx, expected) in case.expected_rewards.iter().enumerate() {
                let actual = result.rewards.get(idx).unwrap_or(&RewardLabel::None);
                if actual == expected {
                    points += 1.0;
                } else {
                    notes.push(format!(
                        "reward mismatch at step {idx}: expected {:?}, got {:?}",
                        expected, actual
                    ));
                }
            }

            let passed = notes.is_empty();
            if passed {
                passed_cases += 1;
            }
            score += points;
            max_score += possible;
            case_scores.push(CaseScore {
                name: case.name,
                passed,
                points,
                possible,
                notes,
            });
        }

        let complexity_penalty =
            0.01 * machine.states as f64 + 0.005 * machine.transitions.len() as f64;

        ScoreSummary {
            benchmark: self.id.to_string(),
            score: score - complexity_penalty,
            max_score,
            passed_cases,
            total_cases: case_scores.len(),
            case_scores,
        }
    }
}

pub fn all() -> Vec<Benchmark> {
    vec![
        formal_ab::benchmark(),
        letterworld::benchmark(),
        officeworld::benchmark(),
        puckworld_sparse::benchmark(),
        puckworld_dense::benchmark(),
        warehouse_regular::benchmark(),
        warehouse_context_free::benchmark(),
        warehouse_context_sensitive::benchmark(),
    ]
}

pub fn get(id: &str) -> Option<Benchmark> {
    all().into_iter().find(|benchmark| benchmark.id == id)
}

pub fn ids() -> Vec<&'static str> {
    all().into_iter().map(|benchmark| benchmark.id).collect()
}

fn repeated(event: &str, n: usize) -> Vec<String> {
    (0..n).map(|_| event.to_string()).collect()
}

fn rewards_none(len: usize) -> Vec<RewardLabel> {
    vec![RewardLabel::None; len]
}

fn rewards_completion_at_end(len: usize) -> Vec<RewardLabel> {
    let mut rewards = rewards_none(len);
    if let Some(last) = rewards.last_mut() {
        *last = RewardLabel::Completion;
    }
    rewards
}

pub fn positive_case(name: impl Into<String>, split: Split, events: Vec<String>) -> TraceCase {
    TraceCase {
        name: name.into(),
        split,
        category: "positive".to_string(),
        expected_rewards: rewards_completion_at_end(events.len()),
        events,
        expect_accept: true,
        expect_fail: false,
    }
}

pub fn dense_positive_case(
    name: impl Into<String>,
    split: Split,
    events: Vec<String>,
    rewards: Vec<RewardLabel>,
) -> TraceCase {
    TraceCase {
        name: name.into(),
        split,
        category: "positive".to_string(),
        events,
        expected_rewards: rewards,
        expect_accept: true,
        expect_fail: false,
    }
}

pub fn negative_case(
    name: impl Into<String>,
    split: Split,
    category: impl Into<String>,
    events: Vec<String>,
) -> TraceCase {
    TraceCase {
        name: name.into(),
        split,
        category: category.into(),
        expected_rewards: rewards_none(events.len()),
        events,
        expect_accept: false,
        expect_fail: true,
    }
}

pub fn reject_case(
    name: impl Into<String>,
    split: Split,
    category: impl Into<String>,
    events: Vec<String>,
) -> TraceCase {
    TraceCase {
        name: name.into(),
        split,
        category: category.into(),
        expected_rewards: rewards_none(events.len()),
        events,
        expect_accept: false,
        expect_fail: false,
    }
}

pub fn concat(parts: &[Vec<String>]) -> Vec<String> {
    parts.iter().flatten().cloned().collect()
}

pub fn repeat_event(event: &str, n: usize) -> Vec<String> {
    repeated(event, n)
}

pub fn with_completion(mut rewards: Vec<RewardLabel>) -> Vec<RewardLabel> {
    if let Some(last) = rewards.last_mut() {
        *last = RewardLabel::Completion;
    }
    rewards
}

pub fn split_range(split: Split) -> std::ops::RangeInclusive<usize> {
    match split {
        Split::Train => 1..=5,
        Split::Validation => 6..=10,
    }
}

pub fn finite_regular_range(split: Split) -> std::ops::RangeInclusive<usize> {
    match split {
        Split::Train => 1..=3,
        Split::Validation => 1..=3,
    }
}
