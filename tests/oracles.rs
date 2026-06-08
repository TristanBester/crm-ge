use crm_ge::benchmarks::{self, Split};

#[test]
fn publication_oracles_score_all_training_and_validation_cases() {
    for benchmark in benchmarks::all() {
        let machine = (benchmark.oracle)();
        for split in [Split::Train, Split::Validation] {
            let score = benchmark.score(&machine, split);
            assert_eq!(
                score.passed_cases, score.total_cases,
                "{} {:?} failed cases: {:?}",
                benchmark.id, split, score.case_scores
            );
        }
    }
}

#[test]
fn every_benchmark_has_required_case_categories() {
    for benchmark in benchmarks::all() {
        let cases = (benchmark.cases)(Split::Train);
        let categories = cases
            .iter()
            .map(|case| case.category.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        assert!(categories.contains("positive"), "{}", benchmark.id);
        assert!(categories.contains("prefix"), "{}", benchmark.id);
        assert!(
            categories.contains("wrong_order") || categories.contains("wrong_count"),
            "{}",
            benchmark.id
        );
    }
}
