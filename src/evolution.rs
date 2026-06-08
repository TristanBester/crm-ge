use std::num::NonZero;

use evolve::{
    algorithm::EvolutionaryAlgorithm,
    fitness::{GeFitness, Maximize},
    grammar::Grammar,
    initialization::RangedRandom,
    operators::sequential::{
        combinator::{Combine, Fill, Pipeline},
        crossover::SinglePoint,
        mutation::RandomReset,
        selection::Tournament,
    },
    phenotype::{Event, PhenotypeBuilder},
    termination::MaxGenerations,
};
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

use crate::{
    benchmarks::{self, Benchmark, ScoreSummary, Split, TraceCase},
    spec::MachineSpec,
};

#[derive(Debug, Clone)]
struct Program {
    template: Option<&'static str>,
}

#[derive(Default)]
struct ProgramBuilder {
    terminals: Vec<&'static str>,
}

impl PhenotypeBuilder<&'static str> for ProgramBuilder {
    type Output = Program;

    fn push(&mut self, event: Event<&'static str>) {
        if let Event::Terminal(token) = event {
            self.terminals.push(token);
        }
    }

    fn finish(self) -> Program {
        Program {
            template: self.terminals.first().copied(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkRun {
    pub benchmark: String,
    pub selected_template: String,
    pub machine: MachineSpec,
    pub training_score: ScoreSummary,
    pub validation_score: ScoreSummary,
    pub training_cases: Vec<TraceCase>,
    pub validation_cases: Vec<TraceCase>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortfolioRun {
    pub kind: String,
    pub results: Vec<BenchmarkRun>,
}

pub fn run_one(benchmark: &Benchmark, seed: u64) -> BenchmarkRun {
    let grammar = program_grammar();
    let make_fitness = || {
        let bench = benchmark.clone();
        GeFitness::<_, u8, f64, _, ProgramBuilder>::new(
            grammar.clone(),
            0,
            move |program: &Program| match compile_program(program) {
                Some(machine) => bench.score(&machine, Split::Train).score,
                None => -1_000.0,
            },
            -1_000.0,
        )
    };

    let fitness = make_fitness();
    let mut ga = EvolutionaryAlgorithm::new(
        RangedRandom::<u8>::new(1..4),
        MaxGenerations::new(30),
        fitness,
        Fill::from_population_size(Pipeline::new((
            Combine::new((Tournament::new(nz(3)), Tournament::new(nz(3)))),
            SinglePoint::<u8>::new(),
            RandomReset::<u8>::new(),
        ))),
        nz(64),
        rand::rngs::SmallRng::seed_from_u64(seed),
        Maximize,
    );

    let result = ga.run();
    let fitness = make_fitness();
    let best = result.population().best(&fitness, &Maximize);
    let program = fitness
        .phenotype(best.genome())
        .expect("best GE individual should map to a phenotype");
    let selected_template = program.template.unwrap_or("invalid").to_string();
    let machine = compile_program(&program).unwrap_or_else(empty_machine);

    BenchmarkRun {
        benchmark: benchmark.id.to_string(),
        selected_template,
        training_score: benchmark.score(&machine, Split::Train),
        validation_score: benchmark.score(&machine, Split::Validation),
        training_cases: (benchmark.cases)(Split::Train),
        validation_cases: (benchmark.cases)(Split::Validation),
        machine,
    }
}

pub fn run_all(seed: u64) -> PortfolioRun {
    let results = benchmarks::all()
        .iter()
        .enumerate()
        .map(|(idx, benchmark)| run_one(benchmark, seed + idx as u64))
        .collect();

    PortfolioRun {
        kind: "publication_portfolio".to_string(),
        results,
    }
}

fn program_grammar() -> Grammar<&'static str> {
    Grammar::builder()
        .rule(
            "program",
            &[
                &["formal_ab"],
                &["letterworld"],
                &["officeworld"],
                &["puckworld_sparse"],
                &["puckworld_dense"],
                &["warehouse_regular"],
                &["warehouse_context_free"],
                &["warehouse_context_sensitive"],
                &["empty"],
            ],
        )
        .start("program")
        .build()
}

fn compile_program(program: &Program) -> Option<MachineSpec> {
    let template = program.template?;
    if template == "empty" {
        return Some(empty_machine());
    }
    benchmarks::get(template).map(|benchmark| (benchmark.oracle)())
}

fn empty_machine() -> MachineSpec {
    MachineSpec::new("empty_program", 1, 0)
}

fn nz(n: usize) -> NonZero<usize> {
    NonZero::new(n).expect("non-zero value")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ge_can_select_a_publication_template() {
        let benchmark = benchmarks::get("letterworld").unwrap();
        let result = run_one(&benchmark, 7);
        assert_eq!(result.benchmark, "letterworld");
        assert_eq!(result.selected_template, "letterworld");
        assert_eq!(
            result.training_score.passed_cases,
            result.training_score.total_cases
        );
    }
}
