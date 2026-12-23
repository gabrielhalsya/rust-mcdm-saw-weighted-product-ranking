# Research notes and references

These notes are an entry point for further study, not a systematic literature review. The project implements one clearly stated SAW normalization and one weighted-product preference variant. Papers may describe related but not identical formulations, so compare equations rather than relying only on method names.

## Core MCDM concepts

A typical MCDM model has a decision matrix, a weight vector, a normalization step where needed, an aggregation rule, and a ranking/selection stage. Stanujkić, Đorđević, and Đorđević describe this structure and discuss why applying different MCDM methods can yield different rankings. Their paper gives the SAW weighted-sum aggregation form.

**Reference**

Stanujkić, D., Đorđević, B., & Đorđević, M. (2013). *Comparative Analysis of Some Prominent MCDM Methods: A Case of Ranking Serbian Banks*. Serbian Journal of Management, 8(2), 213–241. DOI: [10.5937/sjm8-3774](https://doi.org/10.5937/sjm8-3774). [Full paper](https://scindeks-clanci.ceon.rs/data/pdf/1452-4864/2013/1452-48641302213S.pdf).

## SAW normalization and aggregation

The project uses benefit normalization \(x_{ij}/\max_i(x_{ij})\), cost normalization \(\min_i(x_{ij})/x_{ij}\), followed by a weighted sum. These formulas are widely used in SAW examples, but normalization choices are part of the model and should be documented.

A 2022 study specifically assesses normalization techniques for SAW and reports that different normalization choices can produce different alternative rankings.

**Reference**

*Assessing Normalization Techniques for Simple Additive Weighting Method*. Procedia Computer Science, 199 (2022), 1229–1236. DOI: [10.1016/j.procs.2022.01.156](https://doi.org/10.1016/j.procs.2022.01.156). [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1877050922001570).

## Weighted Product / WPM

In a weighted-product model, criterion weights act as exponents. Benefit and cost criteria use positive and negative exponents respectively in common formulations. Published formulations are not all identical: some compute product scores and normalize by their sum; others compare alternatives to an ideal reference. RankLab follows the supplied WP project’s product-score-then-sum-normalize sequence and documents it in `ALGORITHMS.md`.

**Reference**

Nwokoagbara, E., Olaleye, A. K., & Wang, M. (2015). *Biodiesel from Microalgae: The Use of Multi-Criteria Decision Analysis for Strain Selection*. [ScienceDirect article](https://www.sciencedirect.com/science/article/pii/S0016236115006547). The article describes both weighted-sum and weighted-product MCDA approaches and illustrates that method selection can change which alternative ranks first.

## Comparing methods and weights

A 2024 study compares eight MCDM methods under a shared normalization procedure and reports that rankings can differ between methods and that criterion weights influence the resulting order. This supports displaying the two methods independently rather than hiding their differences in an arbitrary average.

**Reference**

Ersoy, N., & Keleş, N. (2024). *Comparison of Multi-Criteria Decision-Making Methods with the Same Normalization Procedure Based on Real-Life Applications*. Operations Research and Decisions, 34(3), 87–100. DOI: [10.37190/ord240305](https://doi.org/10.37190/ord240305). [Article page](https://ord.pwr.edu.pl/Issues/2024/vol34/p3_5).

## Rank reversal and decision context

A 2009 paper provides examples showing that rank reversal is not unique to AHP; it can also occur in SAW and other approaches when alternatives are added or removed. This is a reason to treat rankings as context-dependent outputs and to record the full candidate set used in a calculation.

**Reference**

Wang, Y.-M., & Luo, Y. (2009). *On Rank Reversal in Decision Analysis*. Mathematical and Computer Modelling, 49(5–6), 1221–1229. DOI: [10.1016/j.mcm.2008.06.019](https://doi.org/10.1016/j.mcm.2008.06.019). [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0895717708002860).

## Important research questions for a future version

1. Which normalization method is defensible for each criterion and decision context?
2. Are candidate assessments measured on interval or ratio scales, and are those scales suitable for multiplication in WP?
3. Should weights be elicited from experts, derived using another weighting method, or tested across ranges?
4. How stable are the rankings under small changes to weights and candidate values?
5. What happens when an alternative is added, removed, duplicated, or has missing values?
6. Are criteria job-related, validated, consistently measured, and free from unjustified proxies?
7. How will human reviewers inspect, challenge, document, and override recommendations?

These are not answered by SAW or WP themselves.
