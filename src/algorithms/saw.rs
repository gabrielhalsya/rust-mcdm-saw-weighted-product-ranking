use crate::domain::{CriterionKind, DecisionProblem};

use super::{AlgorithmError, NormalizedWeights, normalize_weights};

#[derive(Clone, Debug)]
pub struct SawResult {
    pub alternative_code: String,
    pub alternative_name: String,
    pub normalized_values: Vec<f64>,
    pub weighted_values: Vec<f64>,
    pub score: f64,
    pub rank: usize,
}

pub fn calculate(
    problem: &DecisionProblem,
    weights: &[f64],
) -> Result<(NormalizedWeights, Vec<SawResult>), AlgorithmError> {
    let normalized_weights = normalize_weights(problem, weights)?;

    let mut minima = vec![f64::INFINITY; problem.criteria.len()];
    let mut maxima = vec![f64::NEG_INFINITY; problem.criteria.len()];

    for alternative in &problem.alternatives {
        for (index, value) in alternative.values.iter().enumerate() {
            minima[index] = minima[index].min(*value);
            maxima[index] = maxima[index].max(*value);
        }
    }

    let mut results = Vec::with_capacity(problem.alternatives.len());

    for alternative in &problem.alternatives {
        let mut normalized_values = Vec::with_capacity(problem.criteria.len());
        let mut weighted_values = Vec::with_capacity(problem.criteria.len());

        for (index, criterion) in problem.criteria.iter().enumerate() {
            let raw_value = alternative.values[index];
            let normalized = match criterion.kind {
                CriterionKind::Benefit => raw_value / maxima[index],
                CriterionKind::Cost => minima[index] / raw_value,
            };
            normalized_values.push(normalized);
            weighted_values.push(normalized * normalized_weights.normalized[index]);
        }

        let score = weighted_values.iter().sum();
        results.push(SawResult {
            alternative_code: alternative.code.to_owned(),
            alternative_name: alternative.name.to_owned(),
            normalized_values,
            weighted_values,
            score,
            rank: 0,
        });
    }

    results.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| left.alternative_code.cmp(&right.alternative_code))
    });
    for (index, row) in results.iter_mut().enumerate() {
        row.rank = index + 1;
    }

    Ok((normalized_weights, results))
}

#[cfg(test)]
mod tests {
    use super::calculate;
    use crate::sample::recruitment_problem;

    #[test]
    fn sample_saw_ranks_reza_first_and_bima_second() {
        let problem = recruitment_problem();
        let (_, results) = calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();

        assert_eq!(results[0].alternative_code, "A-06");
        assert_eq!(results[1].alternative_code, "A-02");
        assert!((results[0].score - 0.9078671328671328).abs() < 1e-12);
    }
}
