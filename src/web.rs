use std::{collections::HashMap, sync::Arc};

use askama::Template;
use axum::{
    Form, Router,
    extract::{State, rejection::FormRejection},
    response::Html,
    routing::get,
};
use serde::Deserialize;
use tower_http::services::ServeDir;

use ranklab::{
    algorithms::{saw, wp},
    domain::{Alternative, DecisionProblem},
};

#[derive(Clone)]
pub struct AppState {
    problem: Arc<DecisionProblem>,
}

impl AppState {
    pub fn new(problem: DecisionProblem) -> Self {
        Self {
            problem: Arc::new(problem),
        }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index).post(compare))
        .route("/health", get(|| async { "ok" }))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state)
}

#[derive(Clone, Deserialize)]
struct WeightForm {
    technical: f64,
    experience: f64,
    communication: f64,
    salary: f64,
}

impl Default for WeightForm {
    fn default() -> Self {
        Self {
            technical: 35.0,
            experience: 25.0,
            communication: 20.0,
            salary: 20.0,
        }
    }
}

impl WeightForm {
    fn values(&self) -> [f64; 4] {
        [
            self.technical,
            self.experience,
            self.communication,
            self.salary,
        ]
    }
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    problem_title: String,
    criteria: Vec<CriterionView>,
    alternatives: Vec<AlternativeView>,
    saw_results: Vec<RankingView>,
    wp_results: Vec<RankingView>,
    saw_traces: Vec<SawTraceView>,
    wp_traces: Vec<WpTraceView>,
    comparison: Vec<ComparisonView>,
    saw_winner: String,
    wp_winner: String,
    winners_match: bool,
    rank_matches: String,
    candidate_count: String,
    criterion_count: String,
    weight_total: String,
    error_message: String,
    has_error: bool,
}

struct CriterionView {
    code: String,
    name: String,
    kind: String,
    kind_class: String,
    field_name: String,
    unit: String,
    description: String,
    input_weight: String,
    normalized_weight: String,
}

struct AlternativeView {
    code: String,
    name: String,
    values: Vec<String>,
}

struct RankingView {
    rank: usize,
    code: String,
    name: String,
    score: String,
    bar_width: String,
}

struct SawTraceView {
    code: String,
    name: String,
    normalized: Vec<String>,
    expression: String,
    score: String,
}

struct WpTraceView {
    code: String,
    name: String,
    expression: String,
    log_terms: String,
    log_s: String,
    scaled_s: String,
    preference: String,
}

struct ComparisonView {
    code: String,
    name: String,
    saw_rank: usize,
    wp_rank: usize,
    displacement: String,
    same_rank: bool,
}

async fn index(State(state): State<AppState>) -> Html<String> {
    render_dashboard(&state.problem, WeightForm::default(), None)
}

async fn compare(
    State(state): State<AppState>,
    form: Result<Form<WeightForm>, FormRejection>,
) -> Html<String> {
    match form {
        Ok(Form(form)) => render_dashboard(&state.problem, form, None),
        Err(_) => render_dashboard(
            &state.problem,
            WeightForm::default(),
            Some("The form could not be read. Default weights are shown.".to_owned()),
        ),
    }
}

fn render_dashboard(
    problem: &DecisionProblem,
    form: WeightForm,
    initial_error: Option<String>,
) -> Html<String> {
    let mut displayed_weights = form.values();
    let (saw_results, wp_results, normalized_weights, error_message) = match (
        saw::calculate(problem, &displayed_weights),
        wp::calculate(problem, &displayed_weights),
    ) {
            (Ok((normalized, saw_rows)), Ok((_, wp_rows))) => {
                (saw_rows, wp_rows, normalized.normalized, initial_error.unwrap_or_default())
            }
            (saw_result, wp_result) => {
                let fallback = WeightForm::default().values();
                displayed_weights = fallback;
                let (normalized, saw_rows) = saw::calculate(problem, &fallback)
                    .expect("the built-in demonstration data and default weights are valid");
                let (_, wp_rows) = wp::calculate(problem, &fallback)
                    .expect("the built-in demonstration data and default weights are valid");
                let calculation_error = saw_result
                    .err()
                    .or_else(|| wp_result.err())
                    .map(|error| error.to_string())
                    .unwrap_or_else(|| "The submitted weights are invalid.".to_owned());
                (
                    saw_rows,
                    wp_rows,
                    normalized.normalized,
                    initial_error.unwrap_or(calculation_error),
                )
            }
        };

    let saw_rank_by_code: HashMap<&str, usize> = saw_results
        .iter()
        .map(|row| (row.alternative_code.as_str(), row.rank))
        .collect();
    let wp_rank_by_code: HashMap<&str, usize> = wp_results
        .iter()
        .map(|row| (row.alternative_code.as_str(), row.rank))
        .collect();

    let saw_best = saw_results.first().expect("demo has alternatives");
    let wp_best = wp_results.first().expect("demo has alternatives");
    let rank_match_count = problem
        .alternatives
        .iter()
        .filter(|alternative| {
            saw_rank_by_code.get(alternative.code) == wp_rank_by_code.get(alternative.code)
        })
        .count();

    let criteria = problem
        .criteria
        .iter()
        .enumerate()
        .map(|(index, criterion)| CriterionView {
            code: criterion.code.to_owned(),
            name: criterion.name.to_owned(),
            kind: criterion.kind.label().to_owned(),
            kind_class: match criterion.kind {
                ranklab::domain::CriterionKind::Benefit => "benefit".to_owned(),
                ranklab::domain::CriterionKind::Cost => "cost".to_owned(),
            },
            field_name: match index {
                0 => "technical".to_owned(),
                1 => "experience".to_owned(),
                2 => "communication".to_owned(),
                _ => "salary".to_owned(),
            },
            unit: criterion.unit.to_owned(),
            description: criterion.description.to_owned(),
            input_weight: format_number(displayed_weights[index], 2),
            normalized_weight: format_number(normalized_weights[index], 4),
        })
        .collect();

    let alternatives = problem
        .alternatives
        .iter()
        .map(alternative_view)
        .collect();

    let saw_max = saw_results
        .iter()
        .map(|row| row.score)
        .fold(0.0_f64, f64::max);
    let wp_max = wp_results
        .iter()
        .map(|row| row.preference)
        .fold(0.0_f64, f64::max);

    let saw_ranking_views = saw_results
        .iter()
        .map(|row| RankingView {
            rank: row.rank,
            code: row.alternative_code.clone(),
            name: row.alternative_name.clone(),
            score: format_number(row.score, 4),
            bar_width: format_bar(row.score, saw_max),
        })
        .collect();
    let wp_ranking_views = wp_results
        .iter()
        .map(|row| RankingView {
            rank: row.rank,
            code: row.alternative_code.clone(),
            name: row.alternative_name.clone(),
            score: format_number(row.preference, 4),
            bar_width: format_bar(row.preference, wp_max),
        })
        .collect();

    let saw_by_code: HashMap<&str, &saw::SawResult> = saw_results
        .iter()
        .map(|row| (row.alternative_code.as_str(), row))
        .collect();
    let wp_by_code: HashMap<&str, &wp::WpResult> = wp_results
        .iter()
        .map(|row| (row.alternative_code.as_str(), row))
        .collect();

    let saw_traces = problem
        .alternatives
        .iter()
        .filter_map(|alternative| saw_by_code.get(alternative.code).map(|row| (alternative, *row)))
        .map(|(alternative, row)| saw_trace_view(problem, alternative, row))
        .collect();

    let wp_traces = problem
        .alternatives
        .iter()
        .filter_map(|alternative| wp_by_code.get(alternative.code).map(|row| (alternative, *row)))
        .map(|(alternative, row)| wp_trace_view(problem, alternative, row))
        .collect();

    let comparison = problem
        .alternatives
        .iter()
        .map(|alternative| {
            let saw_rank = *saw_rank_by_code
                .get(alternative.code)
                .expect("every alternative must have a SAW result");
            let wp_rank = *wp_rank_by_code
                .get(alternative.code)
                .expect("every alternative must have a WP result");
            let difference = wp_rank as isize - saw_rank as isize;
            ComparisonView {
                code: alternative.code.to_owned(),
                name: alternative.name.to_owned(),
                saw_rank,
                wp_rank,
                displacement: if difference > 0 {
                    format!("+{difference}")
                } else {
                    difference.to_string()
                },
                same_rank: saw_rank == wp_rank,
            }
        })
        .collect();

    let weight_total: f64 = displayed_weights.iter().sum();
    let template = IndexTemplate {
        problem_title: problem.title.to_owned(),
        criteria,
        alternatives,
        saw_results: saw_ranking_views,
        wp_results: wp_ranking_views,
        saw_traces,
        wp_traces,
        comparison,
        saw_winner: saw_best.alternative_name.clone(),
        wp_winner: wp_best.alternative_name.clone(),
        winners_match: saw_best.alternative_code == wp_best.alternative_code,
        rank_matches: format!("{rank_match_count} / {}", problem.alternatives.len()),
        candidate_count: problem.alternatives.len().to_string(),
        criterion_count: problem.criteria.len().to_string(),
        weight_total: format_number(weight_total, 2),
        has_error: !error_message.is_empty(),
        error_message,
    };

    Html(template.render().unwrap_or_else(|error| {
        format!(
            r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>RankLab error</title>
<body>
<h1>Template rendering failed</h1>
<pre>{}</pre>
</body>
</html>"#,
            escape_html(&error.to_string())
        )
    }))
}

fn alternative_view(alternative: &Alternative) -> AlternativeView {
    AlternativeView {
        code: alternative.code.to_owned(),
        name: alternative.name.to_owned(),
        values: alternative
            .values
            .iter()
            .map(|value| format_number(*value, 2))
            .collect(),
    }
}

fn saw_trace_view(
    problem: &DecisionProblem,
    alternative: &Alternative,
    result: &saw::SawResult,
) -> SawTraceView {
    let normalized = result
        .normalized_values
        .iter()
        .map(|value| format_number(*value, 4))
        .collect();
    let terms = problem
        .criteria
        .iter()
        .enumerate()
        .map(|(index, criterion)| {
            format!(
                "{} × {} [{}]",
                format_number(result.weighted_values[index] / result.normalized_values[index], 3),
                format_number(result.normalized_values[index], 4),
                criterion.code
            )
        })
        .collect::<Vec<_>>()
        .join(" + ");

    SawTraceView {
        code: alternative.code.to_owned(),
        name: alternative.name.to_owned(),
        normalized,
        expression: format!("{terms} = {}", format_number(result.score, 4)),
        score: format_number(result.score, 4),
    }
}

fn wp_trace_view(
    problem: &DecisionProblem,
    alternative: &Alternative,
    result: &wp::WpResult,
) -> WpTraceView {
    let expression = problem
        .criteria
        .iter()
        .enumerate()
        .map(|(index, criterion)| {
            format!(
                "{}^{} [{}]",
                format_number(alternative.values[index], 2),
                format_number(result.exponents[index], 4),
                criterion.code
            )
        })
        .collect::<Vec<_>>()
        .join(" × ");
    let log_terms = problem
        .criteria
        .iter()
        .enumerate()
        .map(|(index, criterion)| {
            format!(
                "{} [{}]",
                format_number(result.log_contributions[index], 4),
                criterion.code
            )
        })
        .collect::<Vec<_>>()
        .join(" + ");

    WpTraceView {
        code: alternative.code.to_owned(),
        name: alternative.name.to_owned(),
        expression,
        log_terms,
        log_s: format_number(result.log_s, 4),
        scaled_s: format_number(result.scaled_s, 4),
        preference: format_number(result.preference, 4),
    }
}

fn format_number(value: f64, decimals: usize) -> String {
    if value.is_finite() {
        format!("{:.*}", decimals, value)
    } else {
        "—".to_owned()
    }
}

fn format_bar(value: f64, maximum: f64) -> String {
    if maximum <= 0.0 {
        "0".to_owned()
    } else {
        format_number((value / maximum * 100.0).clamp(0.0, 100.0), 1)
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
