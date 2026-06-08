use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CounterTest {
    Zero,
    NonZero,
    Any,
}

impl CounterTest {
    fn matches(&self, value: i32) -> bool {
        match self {
            Self::Zero => value == 0,
            Self::NonZero => value > 0,
            Self::Any => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RewardLabel {
    None,
    Completion,
    Failure,
    Dense(String),
}

impl RewardLabel {
    pub fn dense(label: impl Into<String>) -> Self {
        Self::Dense(label.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalKind {
    Continue,
    Accept,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guard {
    pub event: Option<String>,
    pub counters: Vec<CounterTest>,
}

impl Guard {
    pub fn event(event: impl Into<String>, counters: Vec<CounterTest>) -> Self {
        Self {
            event: Some(event.into()),
            counters,
        }
    }

    pub fn epsilon(counters: Vec<CounterTest>) -> Self {
        Self {
            event: None,
            counters,
        }
    }

    fn matches(&self, event: Option<&str>, counters: &[i32]) -> bool {
        match (&self.event, event) {
            (Some(expected), Some(actual)) if expected == actual => {}
            (None, None) => {}
            _ => return false,
        }

        self.counters
            .iter()
            .zip(counters.iter())
            .all(|(test, value)| test.matches(*value))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transition {
    pub from: usize,
    pub to: usize,
    pub guard: Guard,
    pub deltas: Vec<i32>,
    pub reward: RewardLabel,
    pub terminal: TerminalKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineSpec {
    pub name: String,
    pub states: usize,
    pub counter_count: usize,
    pub initial_state: usize,
    pub initial_counters: Vec<i32>,
    pub transitions: Vec<Transition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    pub accepted: bool,
    pub failed: bool,
    pub undefined_transitions: usize,
    pub counter_underflows: usize,
    pub early_terminal: bool,
    pub final_state: usize,
    pub final_counters: Vec<i32>,
    pub rewards: Vec<RewardLabel>,
    pub terminal_step: Option<usize>,
}

impl MachineSpec {
    pub fn new(name: impl Into<String>, states: usize, counter_count: usize) -> Self {
        Self {
            name: name.into(),
            states,
            counter_count,
            initial_state: 0,
            initial_counters: vec![0; counter_count],
            transitions: Vec::new(),
        }
    }

    pub fn with_initial_counters(mut self, counters: Vec<i32>) -> Self {
        self.initial_counters = counters;
        self
    }

    pub fn add_transition(&mut self, transition: Transition) {
        self.transitions.push(transition);
    }

    pub fn run(&self, events: &[String]) -> SimulationResult {
        let mut state = self.initial_state;
        let mut counters = self.initial_counters.clone();
        let mut rewards = Vec::with_capacity(events.len());
        let mut accepted = false;
        let mut failed = false;
        let mut undefined_transitions = 0;
        let mut counter_underflows = 0;
        let mut terminal_step = None;

        for (step, event) in events.iter().enumerate() {
            if accepted || failed {
                rewards.push(RewardLabel::None);
                continue;
            }

            let mut step_reward = RewardLabel::None;
            match self.apply_transition(Some(event), state, &mut counters) {
                Applied::Transition(next_state, reward, terminal) => {
                    state = next_state;
                    if reward != RewardLabel::None {
                        step_reward = reward;
                    }
                    match terminal {
                        TerminalKind::Accept => {
                            accepted = true;
                            terminal_step = Some(step);
                        }
                        TerminalKind::Fail => {
                            failed = true;
                            terminal_step = Some(step);
                        }
                        TerminalKind::Continue => {}
                    }
                }
                Applied::Undefined => {
                    undefined_transitions += 1;
                    failed = true;
                    terminal_step = Some(step);
                }
                Applied::Underflow => {
                    counter_underflows += 1;
                    failed = true;
                    terminal_step = Some(step);
                }
            }

            if !(accepted || failed) {
                for _ in 0..self
                    .states
                    .saturating_add(self.transitions.len())
                    .saturating_add(1)
                {
                    match self.apply_transition(None, state, &mut counters) {
                        Applied::Transition(next_state, reward, terminal) => {
                            state = next_state;
                            if reward != RewardLabel::None {
                                step_reward = reward;
                            }
                            match terminal {
                                TerminalKind::Accept => {
                                    accepted = true;
                                    terminal_step = Some(step);
                                    break;
                                }
                                TerminalKind::Fail => {
                                    failed = true;
                                    terminal_step = Some(step);
                                    break;
                                }
                                TerminalKind::Continue => {}
                            }
                        }
                        Applied::Undefined => break,
                        Applied::Underflow => {
                            counter_underflows += 1;
                            failed = true;
                            terminal_step = Some(step);
                            break;
                        }
                    }
                }
            }

            rewards.push(step_reward);
        }

        let early_terminal = accepted && terminal_step.is_some_and(|step| step + 1 < events.len());

        SimulationResult {
            accepted,
            failed,
            undefined_transitions,
            counter_underflows,
            early_terminal,
            final_state: state,
            final_counters: counters,
            rewards,
            terminal_step,
        }
    }

    fn apply_transition(&self, event: Option<&str>, state: usize, counters: &mut [i32]) -> Applied {
        for transition in self.transitions.iter().filter(|t| t.from == state) {
            if !transition.guard.matches(event, counters) {
                continue;
            }

            let mut next_counters = counters.to_vec();
            for (value, delta) in next_counters.iter_mut().zip(transition.deltas.iter()) {
                *value += *delta;
                if *value < 0 {
                    return Applied::Underflow;
                }
            }
            counters.copy_from_slice(&next_counters);
            return Applied::Transition(
                transition.to,
                transition.reward.clone(),
                transition.terminal.clone(),
            );
        }

        Applied::Undefined
    }
}

enum Applied {
    Transition(usize, RewardLabel, TerminalKind),
    Undefined,
    Underflow,
}

pub fn transition(
    from: usize,
    to: usize,
    guard: Guard,
    deltas: Vec<i32>,
    reward: RewardLabel,
    terminal: TerminalKind,
) -> Transition {
    Transition {
        from,
        to,
        guard,
        deltas,
        reward,
        terminal,
    }
}
