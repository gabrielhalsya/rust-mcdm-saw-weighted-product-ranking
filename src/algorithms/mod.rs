pub mod saw;
pub mod wp;

use crate::domain::DecisionProblem;

#[derive(Clone, Debug)]
pub struct NormalizedWeights {
    pub normalized: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct AlgorithmError(pub String);

impl std::fmt::Display for AlgorithmError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for AlgorithmError {}

pub fn normalize_weights(
    problem: &DecisionProblem,
    weights: &[f64],
) -> Result<NormalizedWeights, AlgorithmError> {
    problem
        .validate()
        .map_err(AlgorithmError)?;

    if weights.len() != problem.criteria.len() {
        return Err(AlgorithmError(format!(
            "Expected {} weights, received {}.",
            problem.criteria.len(),
            weights.len()
        )));
    }

    if weights.iter().any(|weight| !weight.is_finite() || *weight < 0.0) {
        return Err(AlgorithmError(
            "Weights must be finite numbers greater than or equal to zero.".to_owned(),
        ));
    }

    let total: f64 = weights.iter().sum();
    if !total.is_finite() || total <= 0.0 {
        return Err(AlgorithmError(
            "The sum of weights must be greater than zero.".to_owned(),
        ));
    }

    Ok(NormalizedWeights {
        normalized: weights.iter().map(|weight| weight / total).collect(),
    })
}

