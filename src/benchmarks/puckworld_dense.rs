use crate::benchmarks::{
    Benchmark, Split, TraceCase, concat, dense_positive_case, repeat_event, split_range,
    with_completion,
};
use crate::spec::{MachineSpec, RewardLabel};

use super::machines;

pub fn benchmark() -> Benchmark {
    Benchmark {
        id: "puckworld_dense",
        description: "PuckWorld dense task T1^n T2^n T3^n with dense target-tracking reward labels.",
        oracle,
        cases,
    }
}

fn oracle() -> MachineSpec {
    machines::three_equal(
        "puckworld_dense_oracle",
        "T1",
        "T2",
        "T3",
        &["ADVERSARY"],
        true,
    )
}

fn cases(split: Split) -> Vec<TraceCase> {
    let mut cases = Vec::new();
    for n in split_range(split) {
        let events = concat(&[
            repeat_event("T1", n),
            repeat_event("T2", n),
            repeat_event("T3", n),
        ]);
        let rewards = with_completion(
            events
                .iter()
                .map(|event| RewardLabel::dense(format!("dense_{event}")))
                .collect(),
        );
        cases.push(dense_positive_case(
            format!("puckworld_dense_positive_n{n}"),
            split,
            events,
            rewards,
        ));
        let wrong_order = concat(&[
            repeat_event("T1", n),
            repeat_event("T3", n),
            repeat_event("T2", n),
        ]);
        cases.push(dense_case(
            format!("puckworld_dense_wrong_order_n{n}"),
            split,
            "wrong_order",
            wrong_order,
            (0..n)
                .map(|_| RewardLabel::dense("dense_T1"))
                .chain((0..(2 * n)).map(|_| RewardLabel::None))
                .collect(),
            false,
            true,
        ));
        let prefix = concat(&[repeat_event("T1", n), repeat_event("T2", n)]);
        cases.push(dense_case(
            format!("puckworld_dense_prefix_n{n}"),
            split,
            "prefix",
            prefix.clone(),
            prefix
                .iter()
                .map(|event| RewardLabel::dense(format!("dense_{event}")))
                .collect(),
            false,
            false,
        ));
    }
    cases.push(dense_case(
        format!("puckworld_dense_adversary_{split:?}"),
        split,
        "forbidden_event",
        vec!["T1".to_string(), "ADVERSARY".to_string()],
        vec![RewardLabel::dense("dense_T1"), RewardLabel::None],
        false,
        true,
    ));
    cases
}

fn dense_case(
    name: impl Into<String>,
    split: Split,
    category: impl Into<String>,
    events: Vec<String>,
    expected_rewards: Vec<RewardLabel>,
    expect_accept: bool,
    expect_fail: bool,
) -> TraceCase {
    TraceCase {
        name: name.into(),
        split,
        category: category.into(),
        events,
        expected_rewards,
        expect_accept,
        expect_fail,
    }
}
