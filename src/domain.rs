#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CriterionKind {
    Benefit,
    Cost,
}

impl CriterionKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Benefit => "Benefit",
            Self::Cost => "Cost",
        }
    }

    pub fn exponent_sign(self) -> f64 {
        match self {
            Self::Benefit => 1.0,
            Self::Cost => -1.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Criterion {
    pub code: &'static str,
    pub name: &'static str,
    pub unit: &'static str,
    pub kind: CriterionKind,
    pub description: &'static str,
}

#[derive(Clone, Debug)]
pub struct Alternative {
    pub code: &'static str,
    pub name: &'static str,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug)]
pub struct DecisionProblem {
    pub title: &'static str,
    pub criteria: Vec<Criterion>,
    pub alternatives: Vec<Alternative>,
}

impl DecisionProblem {
    pub fn validate(&self) -> Result<(), String> {
        if self.criteria.is_empty() {
            return Err("At least one criterion is required.".to_owned());
        }
        if self.alternatives.is_empty() {
            return Err("At least one alternative is required.".to_owned());
        }

        for alternative in &self.alternatives {
            if alternative.values.len() != self.criteria.len() {
                return Err(format!(
                    "Alternative {} has {} values, but the problem has {} criteria.",
                    alternative.code,
                    alternative.values.len(),
                    self.criteria.len()
                ));
            }

            for (index, value) in alternative.values.iter().enumerate() {
                if !value.is_finite() || *value <= 0.0 {
                    return Err(format!(
                        "{} / {} must be a finite value greater than zero for this WP example.",
                        alternative.code, self.criteria[index].code
                    ));
                }
            }
        }

        Ok(())
    }
}
