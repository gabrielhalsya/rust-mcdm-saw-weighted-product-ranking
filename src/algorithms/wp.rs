use crate::domain::DecisionProblem;

use super::{AlgorithmError, NormalizedWeights, normalize_weights};

#[derive(Clone, Debug)]
pub struct WpResult {
    pub alternative_code: String,
    pub alternative_name: String,
    pub exponents: Vec<f64>,
    pub log_contributions: Vec<f64>,
    pub log_s: f64,
    pub scaled_s: f64,
    pub preference: f64,
    pub rank: usize,
}

pub fn calculate(
    problem: &DecisionProblem,
    weights: &[f64],
) -> Result<(NormalizedWeights, Vec<WpResult>), AlgorithmError> {
    let normalized_weights = normalize_weights(problem, weights)?;

    let mut results: Vec<WpResult> = problem
        .alternatives
        .iter()
        .map(|alternative| {
            let exponents: Vec<f64> = problem
                .criteria
                .iter()
                .enumerate()
                .map(|(index, criterion)| {
                    normalized_weights.normalized[index] * criterion.kind.exponent_sign()
                })
                .collect();

            let log_contributions: Vec<f64> = alternative
                .values
                .iter()
                .zip(exponents.iter())
                .map(|(value, exponent)| exponent * value.ln())
                .collect();

            let log_s = log_contributions.iter().sum();

            WpResult {
                alternative_code: alternative.code.to_owned(),
                alternative_name: alternative.name.to_owned(),
                exponents,
                log_contributions,
                log_s,
                scaled_s: 0.0,
                preference: 0.0,
                rank: 0,
            }
        })
        .collect();

    // Log-sum-exp keeps the normalized preference stable if raw products become
    // extremely large or small. Ranking is unchanged because exp is monotonic.
    let max_log_s = results
        .iter()
        .map(|row| row.log_s)
        .fold(f64::NEG_INFINITY, f64::max);

    let scaled_total: f64 = results
        .iter()
        .map(|row| (row.log_s - max_log_s).exp())
        .sum();

    if !scaled_total.is_finite() || scaled_total <= 0.0 {
        return Err(AlgorithmError(
            "WP could not normalize the product scores for this dataset.".to_owned(),
        ));
    }

    for row in &mut results {
        row.scaled_s = (row.log_s - max_log_s).exp();
        row.preference = row.scaled_s / scaled_total;
    }

    results.sort_by(|left, right| {
        right
            .preference
            .total_cmp(&left.preference)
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
    fn sample_wp_ranks_reza_first_and_naya_second() {
        let problem = recruitment_problem();
        let (_, results) = calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();

        assert_eq!(results[0].alternative_code, "A-06");
        assert_eq!(results[1].alternative_code, "A-05");
        assert!((results[0].preference - 0.20842213558899458).abs() < 1e-12);
    }

    #[test]
    fn cost_criteria_use_negative_exponents() {
        let problem = recruitment_problem();
        let (_, results) = calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();
        assert!(results.iter().all(|row| row.exponents[3] < 0.0));
    }
}
