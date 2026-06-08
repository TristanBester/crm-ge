use crate::spec::{CounterTest, Guard, MachineSpec, RewardLabel, TerminalKind, transition};

pub fn tests_any(n: usize) -> Vec<CounterTest> {
    vec![CounterTest::Any; n]
}

pub fn tests(values: &[CounterTest]) -> Vec<CounterTest> {
    values.to_vec()
}

pub fn deltas(values: &[i32]) -> Vec<i32> {
    values.to_vec()
}

pub fn add_event(
    machine: &mut MachineSpec,
    from: usize,
    to: usize,
    event: &str,
    counters: Vec<CounterTest>,
    deltas: Vec<i32>,
    reward: RewardLabel,
    terminal: TerminalKind,
) {
    machine.add_transition(transition(
        from,
        to,
        Guard::event(event, counters),
        deltas,
        reward,
        terminal,
    ));
}

pub fn add_epsilon(
    machine: &mut MachineSpec,
    from: usize,
    to: usize,
    counters: Vec<CounterTest>,
    deltas: Vec<i32>,
    reward: RewardLabel,
    terminal: TerminalKind,
) {
    machine.add_transition(transition(
        from,
        to,
        Guard::epsilon(counters),
        deltas,
        reward,
        terminal,
    ));
}

pub fn add_fail(machine: &mut MachineSpec, state: usize, event: &str, counter_count: usize) {
    add_event(
        machine,
        state,
        fail_state(machine),
        event,
        tests_any(counter_count),
        vec![0; counter_count],
        RewardLabel::None,
        TerminalKind::Fail,
    );
}

fn fail_state(machine: &MachineSpec) -> usize {
    machine.states - 1
}

pub fn one_counter_balanced(name: &str, first: &str, second: &str) -> MachineSpec {
    let mut machine = MachineSpec::new(name, 4, 1);
    add_event(
        &mut machine,
        0,
        0,
        first,
        tests_any(1),
        deltas(&[1]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        0,
        1,
        second,
        tests(&[CounterTest::NonZero]),
        deltas(&[-1]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        1,
        1,
        second,
        tests(&[CounterTest::NonZero]),
        deltas(&[-1]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_epsilon(
        &mut machine,
        1,
        2,
        tests(&[CounterTest::Zero]),
        deltas(&[0]),
        RewardLabel::Completion,
        TerminalKind::Accept,
    );

    add_fail(&mut machine, 0, second, 1);
    add_fail(&mut machine, 1, first, 1);
    machine
}

pub fn a_n_b_c_n() -> MachineSpec {
    let mut machine = MachineSpec::new("letterworld_oracle", 4, 1);
    add_event(
        &mut machine,
        0,
        0,
        "A",
        tests_any(1),
        deltas(&[1]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        0,
        1,
        "B",
        tests(&[CounterTest::NonZero]),
        deltas(&[0]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        1,
        1,
        "C",
        tests(&[CounterTest::NonZero]),
        deltas(&[-1]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_epsilon(
        &mut machine,
        1,
        2,
        tests(&[CounterTest::Zero]),
        deltas(&[0]),
        RewardLabel::Completion,
        TerminalKind::Accept,
    );

    for event in ["B", "C"] {
        add_fail(&mut machine, 0, event, 1);
    }
    for event in ["A", "B"] {
        add_fail(&mut machine, 1, event, 1);
    }
    machine
}

pub fn mail_coffee_delivery() -> MachineSpec {
    let mut machine = MachineSpec::new("officeworld_oracle", 5, 2);
    add_event(
        &mut machine,
        0,
        0,
        "MAIL",
        tests_any(2),
        deltas(&[1, 0]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        0,
        1,
        "EMPTY",
        tests(&[CounterTest::NonZero, CounterTest::Any]),
        deltas(&[0, 0]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        1,
        1,
        "COFFEE",
        tests(&[CounterTest::NonZero, CounterTest::Any]),
        deltas(&[-1, 1]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_epsilon(
        &mut machine,
        1,
        2,
        tests(&[CounterTest::Zero, CounterTest::NonZero]),
        deltas(&[0, 0]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        2,
        2,
        "DELIVER",
        tests(&[CounterTest::Any, CounterTest::NonZero]),
        deltas(&[0, -1]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_epsilon(
        &mut machine,
        2,
        3,
        tests(&[CounterTest::Any, CounterTest::Zero]),
        deltas(&[0, 0]),
        RewardLabel::Completion,
        TerminalKind::Accept,
    );

    for event in ["EMPTY", "COFFEE", "DELIVER", "DECORATION"] {
        add_fail(&mut machine, 0, event, 2);
    }
    for event in ["MAIL", "EMPTY", "DELIVER", "DECORATION"] {
        add_fail(&mut machine, 1, event, 2);
    }
    for event in ["MAIL", "EMPTY", "COFFEE", "DECORATION"] {
        add_fail(&mut machine, 2, event, 2);
    }
    machine
}

pub fn three_equal(
    name: &str,
    first: &str,
    second: &str,
    third: &str,
    forbidden: &[&str],
    dense: bool,
) -> MachineSpec {
    let mut machine = MachineSpec::new(name, 5, 2);
    add_event(
        &mut machine,
        0,
        0,
        first,
        tests_any(2),
        deltas(&[1, 0]),
        dense_reward(dense, first),
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        0,
        1,
        second,
        tests(&[CounterTest::NonZero, CounterTest::Any]),
        deltas(&[-1, 1]),
        dense_reward(dense, second),
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        1,
        1,
        second,
        tests(&[CounterTest::NonZero, CounterTest::Any]),
        deltas(&[-1, 1]),
        dense_reward(dense, second),
        TerminalKind::Continue,
    );
    add_epsilon(
        &mut machine,
        1,
        2,
        tests(&[CounterTest::Zero, CounterTest::NonZero]),
        deltas(&[0, 0]),
        RewardLabel::None,
        TerminalKind::Continue,
    );
    add_event(
        &mut machine,
        2,
        2,
        third,
        tests(&[CounterTest::Any, CounterTest::NonZero]),
        deltas(&[0, -1]),
        dense_reward(dense, third),
        TerminalKind::Continue,
    );
    add_epsilon(
        &mut machine,
        2,
        3,
        tests(&[CounterTest::Any, CounterTest::Zero]),
        deltas(&[0, 0]),
        RewardLabel::Completion,
        TerminalKind::Accept,
    );

    for event in [second, third].into_iter().chain(forbidden.iter().copied()) {
        add_fail(&mut machine, 0, event, 2);
    }
    for event in [first, third].into_iter().chain(forbidden.iter().copied()) {
        add_fail(&mut machine, 1, event, 2);
    }
    for event in [first, second].into_iter().chain(forbidden.iter().copied()) {
        add_fail(&mut machine, 2, event, 2);
    }
    machine
}

fn dense_reward(dense: bool, event: &str) -> RewardLabel {
    if dense {
        RewardLabel::dense(format!("dense_{event}"))
    } else {
        RewardLabel::None
    }
}
