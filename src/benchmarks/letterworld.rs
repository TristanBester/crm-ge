use crate::benchmarks::{
    Benchmark, Split, TraceCase, concat, negative_case, positive_case, reject_case, repeat_event,
    split_range,
};
use crate::spec::MachineSpec;

use super::machines;

pub fn benchmark() -> Benchmark {
    Benchmark {
        id: "letterworld",
        description: "LetterWorld publication task L = {A^n B C^n : n >= 1}.",
        oracle,
        cases,
    }
}

fn oracle() -> MachineSpec {
    machines::a_n_b_c_n()
}

fn cases(split: Split) -> Vec<TraceCase> {
    let mut cases = Vec::new();
    for n in split_range(split) {
        cases.push(positive_case(
            format!("letterworld_positive_n{n}"),
            split,
            concat(&[
                repeat_event("A", n),
                vec!["B".to_string()],
                repeat_event("C", n),
            ]),
        ));
        cases.push(reject_case(
            format!("letterworld_prefix_n{n}"),
            split,
            "prefix",
            concat(&[repeat_event("A", n), vec!["B".to_string()]]),
        ));
        cases.push(negative_case(
            format!("letterworld_wrong_order_n{n}"),
            split,
            "wrong_order",
            concat(&[
                repeat_event("A", n),
                repeat_event("C", n),
                vec!["B".to_string()],
            ]),
        ));
        cases.push(reject_case(
            format!("letterworld_too_few_c_n{n}"),
            split,
            "wrong_count",
            concat(&[
                repeat_event("A", n),
                vec!["B".to_string()],
                repeat_event("C", n.saturating_sub(1)),
            ]),
        ));
    }
    cases.push(negative_case(
        format!("letterworld_forbidden_{split:?}"),
        split,
        "forbidden_event",
        vec!["A".to_string(), "C".to_string()],
    ));
    cases
}
