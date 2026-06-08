# Publication-Derived CRM GE Prototype

This prototype evolves symbolic Counting Reward Machine specifications against
the task languages used in the original CRM publication. It uses Rust for the
fast GE/scoring loop and a small Python module for PyCRM-style exported-spec
validation.

The fitness loop does not run RL. It compiles each evolved program to a
`MachineSpec`, simulates symbolic traces, and scores correctness, reward timing,
failure behaviour, counter-zero behaviour, undefined transitions, underflow, and
machine complexity.

## Benchmarks

- `formal_ab`: formal counter-machine example, `A^n B^n`
- `letterworld`: LetterWorld task, `A^n B C^n`
- `officeworld`: `MAIL^n EMPTY COFFEE^n DELIVER^n`
- `puckworld_sparse`: `T1^n T2^n T3^n` with sparse completion reward
- `puckworld_dense`: same task with dense progress reward labels
- `warehouse_regular`: `R^n`, `n in {1,2,3}`, expanded through packing submodules
- `warehouse_context_free`: `R^n G^n`, expanded through packing submodules
- `warehouse_context_sensitive`: `R^n G^n B^n`, expanded through packing submodules

## Usage

```sh
cargo run -- evolve --benchmark letterworld
cargo run -- evolve --benchmark all-publication --out runs/best.json
python3 -m crm_ge_validate runs/best.json --benchmark all-publication
```

## Notes

The `all-publication` command evolves a portfolio of one machine per benchmark.
A single machine cannot satisfy all publication tests at once because some cases
share symbols but require different accepted languages.
