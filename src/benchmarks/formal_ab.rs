use crate::benchmarks::{
    Benchmark, Split, TraceCase, concat, negative_case, positive_case, reject_case, repeat_event,
    split_range,
};
use crate::spec::MachineSpec;

use super::machines;

pub fn benchmark() -> Benchmark {
    Benchmark {
        id: "formal_ab",
        description: "Formal counter-machine example L = {A^n B^n : n >= 1}.",
        oracle,
        cases,
    }
}

fn oracle() -> MachineSpec {
    machines::one_counter_balanced("formal_ab_oracle", "A", "B")
}

fn cases(split: Split) -> Vec<TraceCase> {
    let mut cases = Vec::new();
    for n in split_range(split) {
        cases.push(positive_case(
            format!("formal_ab_positive_n{n}"),
            split,
            concat(&[repeat_event("A", n), repeat_event("B", n)]),
        ));
        cases.push(reject_case(
            format!("formal_ab_prefix_n{n}"),
            split,
            "prefix",
            repeat_event("A", n),
        ));
        cases.push(negative_case(
            format!("formal_ab_wrong_order_n{n}"),
            split,
            "wrong_order",
            concat(&[repeat_event("B", n), repeat_event("A", n)]),
        ));
        cases.push(reject_case(
            format!("formal_ab_too_few_b_n{n}"),
            split,
            "wrong_count",
            concat(&[repeat_event("A", n), repeat_event("B", n.saturating_sub(1))]),
        ));
    }
    cases.push(negative_case(
        format!("formal_ab_forbidden_{split:?}"),
        split,
        "forbidden_event",
        vec!["B".to_string(), "C".to_string()],
    ));
    cases
}
