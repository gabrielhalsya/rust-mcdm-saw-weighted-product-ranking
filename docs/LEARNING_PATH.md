# Learning path

Use this repository as a small study project. Follow the steps in order and verify each result before moving on.

## 1. Understand the data model

Open `src/domain.rs` and `src/sample.rs`.

Identify:

- alternatives (candidates);
- criteria;
- criterion direction (`Benefit` or `Cost`);
- raw decision-matrix values;
- raw importance weights.

Exercise: change one fictional candidate value and predict which method's ranking will be affected. Then run the tests and compare your prediction with the result.

## 2. Understand weight normalization

Open `normalize_weights` in `src/algorithms/mod.rs`.

Try entering `[35, 25, 20, 20]`, `[7, 5, 4, 4]`, and `[0.35, 0.25, 0.20, 0.20]`. All three inputs should produce the same normalized weight vector.

Exercise: explain why multiplying every raw weight by the same positive constant does not change the ranking.

## 3. Trace SAW

Open `src/algorithms/saw.rs`.

For one candidate, calculate each benefit and cost normalization by hand. Multiply each normalized value by its normalized weight, then add the terms.

Exercise: make expected salary a benefit criterion in a local experiment. Observe how the ranking changes and explain why changing a criterion's direction changes the model, not just its presentation.

## 4. Trace WP

Open `src/algorithms/wp.rs`.

Check that benefit criteria have positive exponents and cost criteria have negative exponents. Compute \(\ln(S_i)\) as a sum of exponent-weighted logarithms.

Exercise: replace one matrix value with zero. Observe that validation rejects the problem instead of silently inventing a value. Explain why a zero value is problematic for the standard multiplicative formula.

## 5. Compare rankings

Open the comparison section in `templates/index.html` and the view-model construction in `src/web.rs`.

Exercise: raise the communication weight while reducing the experience weight. Record the changes to:

- SAW's top candidate;
- WP's top candidate;
- the number of candidates at the same rank position;
- each candidate's rank displacement.

Do not assume that a large weight change affects both methods in the same way.

## 6. Extend with tests first

Before adding a criterion or alternative, write a test for the expected shape or mathematical property.

Useful properties to test:

- normalized weights sum to 1;
- negative weights are rejected;
- all-zero weights are rejected;
- non-positive matrix values are rejected for this WP formulation;
- WP preference values sum to 1;
- higher benefit values do not reduce the SAW normalized value when other alternatives are fixed;
- lower cost values do not reduce the SAW normalized value when other alternatives are fixed;
- rankings are deterministic when scores tie.

## 7. Think beyond the code

Before applying a method to a real decision:

- justify each criterion using job analysis;
- validate that each criterion is job-related and measured consistently;
- explain the source of each weight;
- define missing-data and tie policies;
- assess the scale properties of every input, especially for WP;
- run sensitivity analysis;
- evaluate fairness and adverse impact;
- preserve accountable human review.

The algorithms can calculate a ranking correctly while the underlying decision model is still inappropriate.
