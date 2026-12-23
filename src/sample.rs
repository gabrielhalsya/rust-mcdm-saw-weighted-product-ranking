use crate::domain::{Alternative, Criterion, CriterionKind, DecisionProblem};

pub fn recruitment_problem() -> DecisionProblem {
    DecisionProblem {
        title: "Illustrative software-role recruitment",
        criteria: vec![
            Criterion {
                code: "C1",
                name: "Technical assessment",
                unit: "score / 100",
                kind: CriterionKind::Benefit,
                description: "Higher assessment scores are preferred.",
            },
            Criterion {
                code: "C2",
                name: "Relevant experience",
                unit: "years",
                kind: CriterionKind::Benefit,
                description: "More relevant experience is preferred in this example.",
            },
            Criterion {
                code: "C3",
                name: "Communication",
                unit: "score / 100",
                kind: CriterionKind::Benefit,
                description: "Higher structured-interview scores are preferred.",
            },
            Criterion {
                code: "C4",
                name: "Expected salary",
                unit: "IDR million / month",
                kind: CriterionKind::Cost,
                description: "A lower expectation is preferred, all else equal.",
            },
        ],
        alternatives: vec![
            Alternative {
                code: "A-01",
                name: "Nadira Putri",
                values: vec![60.0, 3.0, 82.0, 10.0],
            },
            Alternative {
                code: "A-02",
                name: "Bima Mahendra",
                values: vec![91.0, 10.0, 72.0, 15.0],
            },
            Alternative {
                code: "A-03",
                name: "Citra Anjani",
                values: vec![65.0, 7.0, 64.0, 19.0],
            },
            Alternative {
                code: "A-04",
                name: "Daffa Ramadhan",
                values: vec![63.0, 1.0, 81.0, 18.0],
            },
            Alternative {
                code: "A-05",
                name: "Naya Kurnia",
                values: vec![71.0, 10.0, 70.0, 9.0],
            },
            Alternative {
                code: "A-06",
                name: "Reza Firmansyah",
                values: vec![83.0, 9.0, 88.0, 11.0],
            },
        ],
    }
}
