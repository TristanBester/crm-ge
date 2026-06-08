use crate::benchmarks::{
    Benchmark, Split, TraceCase, concat, negative_case, positive_case, reject_case, repeat_event,
    split_range,
};
use crate::spec::MachineSpec;

use super::machines;

pub fn benchmark() -> Benchmark {
    Benchmark {
        id: "puckworld_sparse",
        description: "PuckWorld sparse task T1^n T2^n T3^n with adversary/non-active target failures.",
        oracle,
        cases,
    }
}

fn oracle() -> MachineSpec {
    machines::three_equal(
        "puckworld_sparse_oracle",
        "T1",
        "T2",
        "T3",
        &["ADVERSARY"],
        false,
    )
}

fn cases(split: Split) -> Vec<TraceCase> {
    let mut cases = Vec::new();
    for n in split_range(split) {
        cases.push(positive_case(
            format!("puckworld_sparse_positive_n{n}"),
            split,
            concat(&[
                repeat_event("T1", n),
                repeat_event("T2", n),
                repeat_event("T3", n),
            ]),
        ));
        cases.push(negative_case(
            format!("puckworld_sparse_wrong_order_n{n}"),
            split,
            "wrong_order",
            concat(&[
                repeat_event("T1", n),
                repeat_event("T3", n),
                repeat_event("T2", n),
            ]),
        ));
        cases.push(reject_case(
            format!("puckworld_sparse_prefix_n{n}"),
            split,
            "prefix",
            concat(&[repeat_event("T1", n), repeat_event("T2", n)]),
        ));
        cases.push(reject_case(
            format!("puckworld_sparse_too_few_t3_n{n}"),
            split,
            "wrong_count",
            concat(&[
                repeat_event("T1", n),
                repeat_event("T2", n),
                repeat_event("T3", n.saturating_sub(1)),
            ]),
        ));
    }
    cases.push(negative_case(
        format!("puckworld_sparse_adversary_{split:?}"),
        split,
        "forbidden_event",
        vec!["T1".to_string(), "ADVERSARY".to_string()],
    ));
    cases
}
