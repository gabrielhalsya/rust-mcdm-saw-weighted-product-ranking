# Algorithm reference: SAW and Weighted Product

This document specifies exactly what RankLab calculates. It intentionally distinguishes the implemented formulas from the wider family of MCDM variants described in the literature.

## 1. Define the decision problem

Let:

- \(A_i\) be alternative/candidate \(i\), with \(i=1,\ldots,m\);
- \(C_j\) be criterion \(j\), with \(j=1,\ldots,n\);
- \(x_{ij}\) be the raw value for alternative \(i\) on criterion \(j\);
- \(a_j\) be the user-entered raw importance weight for criterion \(j\);
- \(w_j\) be the normalized criterion weight.

The raw performance matrix is:

\[
X = [x_{ij}]_{m\times n}
\]

Weights are normalized as:

\[
w_j = \frac{a_j}{\sum_{k=1}^{n} a_k}
\qquad\text{and}\qquad
\sum_{j=1}^{n} w_j = 1
\]

The web form accepts any finite, non-negative raw weights as long as their sum is greater than zero. The example starts with \([35,25,20,20]\), which becomes \([0.35,0.25,0.20,0.20]\).

A zero weight is permitted and means that the criterion is ignored by both methods. All-zero weights are rejected.

## 2. SAW — Simple Additive Weighting

SAW first normalizes each criterion against the alternatives in the current decision matrix.

For a benefit criterion, where higher is preferred:

\[
r_{ij} = \frac{x_{ij}}{\max_i(x_{ij})}
\]

For a cost criterion, where lower is preferred:

\[
r_{ij} = \frac{\min_i(x_{ij})}{x_{ij}}
\]

The final SAW value is the weighted sum:

\[
V_i^{SAW} = \sum_{j=1}^{n} w_j r_{ij}
\]

The app sorts alternatives by descending \(V_i^{SAW}\). The largest value ranks first.

**Interpretation:** every criterion contributes an additive amount. A higher contribution on one criterion can compensate for a lower contribution on another criterion. This is an additive/linear trade-off assumption.

### SAW trace in the application

For every candidate, RankLab displays:

- each normalized criterion value \(r_{ij}\);
- the weighted term \(w_j r_{ij}\);
- the sum of all weighted terms;
- the final rank.

The normalization denominator/minimum is calculated from the sample alternatives currently in the app.

## 3. WP — Weighted Product

RankLab implements the **weighted product score with sum-normalized preference** used by the supplied WP PHP project. There are multiple WP/WPM formulations in the literature, including formulations that compare an alternative with an ideal alternative. This repository documents and tests its selected variant instead of presenting one formula as the only possible WP definition.

After normalizing the weights, the exponent for criterion \(j\) is:

\[
e_j = s_j w_j
\]

where:

\[
s_j =
\begin{cases}
+1 & \text{benefit criterion}\\
-1 & \text{cost criterion}
\end{cases}
\]

The candidate product score is:

\[
S_i = \prod_{j=1}^{n} x_{ij}^{e_j}
\]

The normalized preference value is:

\[
V_i^{WP} = \frac{S_i}{\sum_{k=1}^{m} S_k}
\]

The app sorts alternatives by descending \(V_i^{WP}\). The largest preference value ranks first.

**Interpretation:** each criterion contributes multiplicatively through its exponent. The relative effect of a criterion depends on the candidate's value for that criterion, not just on a fixed additive increment.

### WP trace and numerical stability

Directly multiplying many powered terms can overflow or underflow. Since:

\[
\ln(S_i) = \sum_{j=1}^{n} e_j \ln(x_{ij})
\]

RankLab calculates \(\ln(S_i)\), then uses a common shift:

\[
q_i = \exp(\ln(S_i)-M)
\quad\text{where}\quad
M = \max_i \ln(S_i)
\]

Then:

\[
V_i^{WP} = \frac{q_i}{\sum_{k=1}^{m}q_k}
\]

This is mathematically equivalent to dividing the original products by their sum because the same positive scaling factor is applied to every alternative. It is a numerical implementation detail, not a different ranking method.

The UI shows the exponent expression, \(\ln(S_i)\), shifted/scaled product \(q_i\), and normalized preference \(V_i^{WP}\).

## 4. Why positive values are required here

The implemented product formula uses \(\ln(x_{ij})\), and the usual real-valued weighted product calculation is not defined for zero or negative inputs when arbitrary fractional exponents are used.

Therefore the sample engine rejects non-finite, zero, and negative decision-matrix values. It does **not** silently replace zero with a tiny epsilon, add a constant, or impute missing values.

If a future dataset contains zero values, the project needs an explicit, justified transformation or a different model formulation. The transformation must be documented because it can change results.

## 5. Why SAW and WP can disagree

The two methods aggregate the same evidence differently:

- SAW adds weighted normalized contributions.
- WP multiplies powered raw values and then normalizes the product scores.

Their scores have different meanings and scales. RankLab displays them separately and never averages them.

The example dataset is intentionally selected so that the middle of the order differs between SAW and WP while the first-place alternative is shared under the default weights. This makes the difference visible without pretending one method is universally superior.

## 6. Ranking and tie policy

Scores are sorted from highest to lowest. If floating-point scores compare equal, the alternative code is used as a deterministic secondary sort key. The displayed positions are then sequential (1, 2, 3, ...); equal values do not receive shared ranks in this demo.

## 7. Model boundaries

- A weight is a decision-maker's preference input, not an objective truth.
- A benefit/cost label is a modelling decision that must match the problem.
- Normalization can depend on the alternatives included in the decision matrix.
- Changing the criteria, weights, values, units, or candidate set can change the ranking.
- WP's multiplicative structure needs positive values and a defensible numeric scale. A purely ordinal rating scale may not justify ratio-based multiplication.
- This implementation does not handle missing values, uncertainty, assessor disagreement, criterion thresholds, legal eligibility gates, or fairness validation.
- The system does not make a hiring decision and must not be treated as an automated hiring authority.
