# RankLab

**An interactive, Rust-powered learning lab for SAW and Weighted Product ranking.**

RankLab puts two multi-criteria decision-making (MCDM) methods against the same fictional recruitment dataset. Change criterion weights, recalculate both methods, inspect intermediate values, and compare the resulting order.

> This is a portfolio and educational demonstration. It is not machine learning, an applicant-tracking system, or a tool for making real hiring decisions.

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)
![Methods](https://img.shields.io/badge/Methods-SAW%20%2B%20WP-647b42)
![Frontend](https://img.shields.io/badge/Frontend-HTML%20%2B%20CSS-5278bd)

## Why this project exists

Two older PHP projects demonstrated SAW-based recruitment and WP-based alternative ranking in separate applications. RankLab brings the methods into one small, auditable project:

- one decision matrix and one fictional recruitment scenario;
- independent SAW and WP calculations using the same criteria and normalized weights;
- adjustable weights, with no requirement that the raw inputs add to 100;
- benefit and cost criteria;
- side-by-side rankings and rank displacement;
- visible normalization, weighted terms, WP exponents, and preference values;
- pure Rust calculation modules with unit and integration tests.

The old PHP, MySQL, WordPress, login, administrator, and unrelated tutoring-center functionality are intentionally not reproduced. The demo stores no candidate information and has no database.

## Preview the example

Default raw weights: **35 / 25 / 20 / 20**. Both methods normalize them to sum to 1 before calculation.

| Criterion | Direction | Unit | Raw weight |
|---|---|---:|---:|
| Technical assessment | Benefit | score / 100 | 35 |
| Relevant experience | Benefit | years | 25 |
| Communication | Benefit | score / 100 | 20 |
| Expected salary | Cost | IDR million / month | 20 |

All candidates and values are fictional. The ranking result is calculated from these values and example weights; it is not an evaluation of real people.

### Default ranking comparison

With the example weights above, the methods produce these orders:

| Rank | SAW | WP |
|---:|---|---|
| 1 | A-06 — Reza Firmansyah | A-06 — Reza Firmansyah |
| 2 | A-02 — Bima Mahendra | A-05 — Naya Kurnia |
| 3 | A-05 — Naya Kurnia | A-02 — Bima Mahendra |
| 4 | A-01 — Nadira Putri | A-03 — Citra Anjani |
| 5 | A-03 — Citra Anjani | A-01 — Nadira Putri |
| 6 | A-04 — Daffa Ramadhan | A-04 — Daffa Ramadhan |

Only 2 of the 6 alternatives keep the exact same position. This is a demonstration of method-dependent ranking, not evidence that one ordering is more correct.

## Features

### SAW — Simple Additive Weighting

1. Normalize each criterion according to its direction.
2. Multiply each normalized value by its normalized weight.
3. Sum the weighted values per candidate.
4. Rank from highest to lowest.

### WP — Weighted Product

1. Normalize the criteria weights.
2. Use each weight as an exponent: positive for benefit, negative for cost.
3. Multiply the powered criterion values.
4. Normalize the product scores into preference values that sum to 1.
5. Rank from highest to lowest.

The implementation evaluates WP in the log domain to reduce overflow and underflow risk. See [`docs/ALGORITHMS.md`](docs/ALGORITHMS.md) for the exact equations, input assumptions, and implementation notes.

## Run locally

Requirements:

- Rust stable with the Rust 2024 edition (Rust 1.88 or newer).
- Cargo.

```bash
# Clone the repository, then enter it.
cargo run
```

Open <http://127.0.0.1:3000>.

To use a different port:

```bash
PORT=8080 cargo run --release
```

PowerShell:

```powershell
$env:PORT = "8080"
cargo run --release
```

The app binds to `127.0.0.1` by default. Static CSS is served from `static/`.

## Test and quality checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

A GitHub Actions workflow runs these checks on pushes and pull requests.

## Project structure

```text
ranklab/
├── .github/workflows/ci.yml
├── docs/
│   ├── ALGORITHMS.md
│   ├── LEARNING_PATH.md
│   ├── RESEARCH_NOTES.md
│   └── SOURCE_MIGRATION.md
├── src/
│   ├── algorithms/
│   │   ├── mod.rs
│   │   ├── saw.rs
│   │   └── wp.rs
│   ├── domain.rs
│   ├── lib.rs
│   ├── main.rs
│   ├── sample.rs
│   └── web.rs
├── static/styles.css
├── templates/index.html
├── tests/algorithm_examples.rs
├── Cargo.toml
└── README.md
```

## Design decisions

- **One problem, two methods.** The methods receive identical alternatives, criteria, directions, and normalized weights.
- **No blended score.** SAW and WP remain separate. Their numeric scales are not averaged.
- **Server-side calculations.** Rust owns the calculation; the browser receives rendered HTML.
- **No frontend framework.** The interface is HTML and hand-written CSS. No JavaScript is needed for the current interactions.
- **No persistence.** The application uses a fixed sample dataset so the algorithm is easy to inspect and run.
- **Explicit validation.** Weights must be finite and non-negative, with a positive total. The current WP formulation requires every matrix value to be finite and strictly positive.
- **Deterministic tie handling.** Equal scores are ordered by alternative code, then assigned sequential display positions.

## Important limitations

1. **Not AI or machine learning.** SAW and WP are deterministic MCDM methods. They do not train on historical recruitment outcomes or predict future job performance.
2. **Weights are human inputs.** The project does not estimate, learn, or justify the weights.
3. **The sample criteria are illustrative.** Expected salary as a cost and experience as a benefit are modelling choices for the demo, not universal recruitment rules.
4. **WP input-scale assumptions matter.** A multiplicative model needs positive numeric inputs. A rating scale that is merely ordinal may not have a meaningful ratio interpretation; do not treat an arbitrary 4/5 rating as mathematically twice a 2/5 rating.
5. **No missing-data policy is implemented.** Incomplete evaluations need an explicit policy before they can enter either method.
6. **Rankings depend on the model.** Criterion selection, direction, weights, scales, and the alternative set can influence results. A ranking is not proof of candidate quality.
7. **Human review is mandatory for any real-world use.** This portfolio demo must not automatically accept, reject, or shortlist real applicants.

## Research and learning

- [`docs/ALGORITHMS.md`](docs/ALGORITHMS.md) — formulas and implementation details.
- [`docs/LEARNING_PATH.md`](docs/LEARNING_PATH.md) — a guided route through the project.
- [`docs/RESEARCH_NOTES.md`](docs/RESEARCH_NOTES.md) — selected academic sources and modelling cautions.
- [`docs/SOURCE_MIGRATION.md`](docs/SOURCE_MIGRATION.md) — what was carried forward from the supplied projects.

## License

MIT. See [`LICENSE`](LICENSE).
