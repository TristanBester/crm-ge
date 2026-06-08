use crate::benchmarks::{
    Benchmark, Split, TraceCase, concat, dense_positive_case, finite_regular_range, negative_case,
    with_completion,
};
use crate::spec::{CounterTest, MachineSpec, RewardLabel, TerminalKind};

use super::machines;

const COLORS: [&str; 3] = ["R", "G", "B"];
const STEPS: [&str; 5] = ["APPROACH", "ALIGN", "GRASP", "TRANSPORT", "RELEASE"];

pub fn benchmark() -> Benchmark {
    Benchmark {
        id: "warehouse_regular",
        description: "WarehouseWorld regular task R^n, n in {1,2,3}, using expanded packing submodules.",
        oracle,
        cases,
    }
}

fn oracle() -> MachineSpec {
    let mut machine = MachineSpec::new("warehouse_regular_oracle", 8, 1);
    for n in 1..=3 {
        machines::add_event(
            &mut machine,
            0,
            1,
            &format!("ORDER_R_{n}"),
            machines::tests_any(1),
            machines::deltas(&[n]),
            RewardLabel::None,
            TerminalKind::Continue,
        );
    }
    for n in 4..=10 {
        machines::add_fail(&mut machine, 0, &format!("ORDER_R_{n}"), 1);
    }
    add_product_module(&mut machine, 1, "R", 1, true);
    machines::add_epsilon(
        &mut machine,
        1,
        6,
        machines::tests(&[CounterTest::Zero]),
        machines::deltas(&[0]),
        RewardLabel::Completion,
        TerminalKind::Accept,
    );
    add_wrong_color_failures(&mut machine, 1, &["G", "B"], 1);
    machine
}

fn cases(split: Split) -> Vec<TraceCase> {
    let mut cases = Vec::new();
    for n in finite_regular_range(split) {
        let events = concat(&[vec![format!("ORDER_R_{n}")], repeated_product("R", n)]);
        cases.push(dense_positive_case(
            format!("warehouse_regular_positive_n{n}"),
            split,
            events.clone(),
            with_completion(dense_rewards_for(&events)),
        ));
        let prefix = concat(&[
            vec![format!("ORDER_R_{n}")],
            repeated_product("R", n.saturating_sub(1)),
        ]);
        cases.push(dense_case(
            format!("warehouse_regular_prefix_n{n}"),
            split,
            "prefix",
            prefix.clone(),
            dense_rewards_for(&prefix),
            false,
            false,
        ));
    }
    for n in 4..=10 {
        cases.push(negative_case(
            format!("warehouse_regular_out_of_language_n{n}"),
            split,
            "wrong_count",
            concat(&[vec![format!("ORDER_R_{n}")], repeated_product("R", n)]),
        ));
    }
    cases.push(negative_case(
        format!("warehouse_regular_wrong_colour_{split:?}"),
        split,
        "wrong_order",
        concat(&[vec!["ORDER_R_2".to_string()], repeated_product("G", 1)]),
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

fn add_product_module(
    machine: &mut MachineSpec,
    start: usize,
    color: &str,
    counter_index: usize,
    loop_to_start: bool,
) {
    let counter_count = machine.counter_count;
    for (idx, step) in STEPS.iter().enumerate() {
        let from = start + idx;
        let to = if idx + 1 == STEPS.len() {
            if loop_to_start {
                start
            } else {
                start + idx + 1
            }
        } else {
            start + idx + 1
        };
        let mut delta = vec![0; counter_count];
        if *step == "RELEASE" {
            delta[counter_index - 1] = -1;
        }
        machines::add_event(
            machine,
            from,
            to,
            &format!("{color}_{step}"),
            release_counter_test(counter_count, counter_index, *step),
            delta,
            RewardLabel::dense(format!("dense_{color}_{step}")),
            TerminalKind::Continue,
        );
    }
}

fn release_counter_test(
    counter_count: usize,
    counter_index: usize,
    step: &str,
) -> Vec<CounterTest> {
    let mut tests = machines::tests_any(counter_count);
    if step == "RELEASE" {
        tests[counter_index - 1] = CounterTest::NonZero;
    }
    tests
}

fn add_wrong_color_failures(
    machine: &mut MachineSpec,
    state: usize,
    colors: &[&str],
    counter_count: usize,
) {
    for color in colors {
        for step in STEPS {
            machines::add_fail(machine, state, &format!("{color}_{step}"), counter_count);
        }
    }
}

pub(crate) fn repeated_product(color: &str, n: usize) -> Vec<String> {
    (0..n)
        .flat_map(|_| STEPS.iter().map(move |step| format!("{color}_{step}")))
        .collect()
}

pub(crate) fn dense_rewards_for(events: &[String]) -> Vec<RewardLabel> {
    events
        .iter()
        .map(|event| {
            if event.starts_with("ORDER_") {
                RewardLabel::None
            } else {
                RewardLabel::dense(format!("dense_{event}"))
            }
        })
        .collect()
}

#[allow(dead_code)]
fn _all_events() -> Vec<String> {
    COLORS
        .iter()
        .flat_map(|color| STEPS.iter().map(move |step| format!("{color}_{step}")))
        .collect()
}
