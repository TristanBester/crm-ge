use crate::benchmarks::{
    Benchmark, Split, TraceCase, concat, negative_case, positive_case, reject_case, repeat_event,
    split_range,
};
use crate::spec::MachineSpec;

use super::machines;

pub fn benchmark() -> Benchmark {
    Benchmark {
        id: "officeworld",
        description: "OfficeWorld mail/coffee/delivery task MAIL^n EMPTY COFFEE^n DELIVER^n.",
        oracle,
        cases,
    }
}

fn oracle() -> MachineSpec {
    machines::mail_coffee_delivery()
}

fn cases(split: Split) -> Vec<TraceCase> {
    let mut cases = Vec::new();
    for n in split_range(split) {
        cases.push(positive_case(
            format!("officeworld_positive_n{n}"),
            split,
            concat(&[
                repeat_event("MAIL", n),
                vec!["EMPTY".to_string()],
                repeat_event("COFFEE", n),
                repeat_event("DELIVER", n),
            ]),
        ));
        cases.push(negative_case(
            format!("officeworld_wrong_order_n{n}"),
            split,
            "wrong_order",
            concat(&[
                repeat_event("MAIL", n),
                repeat_event("COFFEE", n),
                vec!["EMPTY".to_string()],
                repeat_event("DELIVER", n),
            ]),
        ));
        cases.push(negative_case(
            format!("officeworld_deliver_early_n{n}"),
            split,
            "wrong_count",
            concat(&[
                repeat_event("MAIL", n),
                vec!["EMPTY".to_string()],
                repeat_event("COFFEE", n.saturating_sub(1)),
                vec!["DELIVER".to_string()],
            ]),
        ));
        cases.push(reject_case(
            format!("officeworld_prefix_n{n}"),
            split,
            "prefix",
            concat(&[
                repeat_event("MAIL", n),
                vec!["EMPTY".to_string()],
                repeat_event("COFFEE", n),
            ]),
        ));
    }
    cases.push(negative_case(
        format!("officeworld_decoration_{split:?}"),
        split,
        "forbidden_event",
        vec!["MAIL".to_string(), "DECORATION".to_string()],
    ));
    cases
}
