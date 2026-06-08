use crate::benchmarks::{
    Benchmark, Split, TraceCase, concat, dense_positive_case, split_range, with_completion,
};
use crate::spec::{CounterTest, MachineSpec, RewardLabel, TerminalKind};

use super::machines;
use super::warehouse_regular::{dense_rewards_for, repeated_product};

pub fn benchmark() -> Benchmark {
    Benchmark {
        id: "warehouse_context_sensitive",
        description: "WarehouseWorld context-sensitive task R^n G^n B^n using expanded packing submodules.",
        oracle,
        cases,
    }
}

fn oracle() -> MachineSpec {
    let mut machine = MachineSpec::new("warehouse_context_sensitive_oracle", 20, 3);
    for n in 1..=10 {
        machines::add_event(
            &mut machine,
            0,
            1,
            &format!("ORDER_{n}"),
            machines::tests_any(3),
            machines::deltas(&[n, n, n]),
            RewardLabel::None,
            TerminalKind::Continue,
        );
    }
    add_product_module(&mut machine, 1, "R", 0, 1);
    machines::add_epsilon(
        &mut machine,
        1,
        7,
        machines::tests(&[CounterTest::Zero, CounterTest::NonZero, CounterTest::Any]),
        machines::deltas(&[0, 0, 0]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_product_module(&mut machine, 7, "G", 1, 7);
    machines::add_epsilon(
        &mut machine,
        7,
        13,
        machines::tests(&[CounterTest::Any, CounterTest::Zero, CounterTest::NonZero]),
        machines::deltas(&[0, 0, 0]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_product_module(&mut machine, 13, "B", 2, 13);
    machines::add_epsilon(
        &mut machine,
        13,
        18,
        machines::tests(&[CounterTest::Any, CounterTest::Any, CounterTest::Zero]),
        machines::deltas(&[0, 0, 0]),
        RewardLabel::Completion,
        TerminalKind::Accept,
    );
    add_colour_failures(&mut machine, 1, &["G", "B"], 3);
    add_colour_failures(&mut machine, 7, &["R", "B"], 3);
    add_colour_failures(&mut machine, 13, &["R", "G"], 3);
    machine
}

fn cases(split: Split) -> Vec<TraceCase> {
    let mut cases = Vec::new();
    for n in split_range(split) {
        let events = concat(&[
            vec![format!("ORDER_{n}")],
            repeated_product("R", n),
            repeated_product("G", n),
            repeated_product("B", n),
        ]);
        cases.push(dense_positive_case(
            format!("warehouse_context_sensitive_positive_n{n}"),
            split,
            events.clone(),
            with_completion(dense_rewards_for(&events)),
        ));
        let wrong_order = concat(&[
            vec![format!("ORDER_{n}")],
            repeated_product("R", n),
            repeated_product("B", 1),
            repeated_product("G", n),
        ]);
        let valid_red_prefix = concat(&[vec![format!("ORDER_{n}")], repeated_product("R", n)]);
        let mut wrong_order_rewards = dense_rewards_for(&valid_red_prefix);
        wrong_order_rewards
            .extend((0..(wrong_order.len() - valid_red_prefix.len())).map(|_| RewardLabel::None));
        cases.push(dense_case(
            format!("warehouse_context_sensitive_wrong_order_n{n}"),
            split,
            "wrong_order",
            wrong_order,
            wrong_order_rewards,
            false,
            true,
        ));
        let prefix = concat(&[
            vec![format!("ORDER_{n}")],
            repeated_product("R", n),
            repeated_product("G", n),
            repeated_product("B", n.saturating_sub(1)),
        ]);
        cases.push(dense_case(
            format!("warehouse_context_sensitive_prefix_n{n}"),
            split,
            "prefix",
            prefix.clone(),
            dense_rewards_for(&prefix),
            false,
            false,
        ));
    }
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
    loop_state: usize,
) {
    let counter_count = machine.counter_count;
    for (idx, step) in ["APPROACH", "ALIGN", "GRASP", "TRANSPORT", "RELEASE"]
        .iter()
        .enumerate()
    {
        let from = start + idx;
        let to = if *step == "RELEASE" {
            loop_state
        } else {
            start + idx + 1
        };
        let mut delta = vec![0; counter_count];
        let mut tests = machines::tests_any(counter_count);
        if *step == "RELEASE" {
            delta[counter_index] = -1;
            tests[counter_index] = CounterTest::NonZero;
        }
        machines::add_event(
            machine,
            from,
            to,
            &format!("{color}_{step}"),
            tests,
            delta,
            RewardLabel::dense(format!("dense_{color}_{step}")),
            TerminalKind::Continue,
        );
    }
}

fn add_colour_failures(
    machine: &mut MachineSpec,
    state: usize,
    colors: &[&str],
    counter_count: usize,
) {
    for color in colors {
        for step in ["APPROACH", "ALIGN", "GRASP", "TRANSPORT", "RELEASE"] {
            machines::add_fail(machine, state, &format!("{color}_{step}"), counter_count);
        }
    }
}
