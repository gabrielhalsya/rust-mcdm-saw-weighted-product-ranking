use ranklab::{
    algorithms::{normalize_weights, saw, wp},
    sample::recruitment_problem,
};

#[test]
fn both_methods_receive_the_same_normalized_weights() {
    let problem = recruitment_problem();
    let raw_weights = [35.0, 25.0, 20.0, 20.0];
    let (saw_weights, _) = saw::calculate(&problem, &raw_weights).unwrap();
    let (wp_weights, _) = wp::calculate(&problem, &raw_weights).unwrap();

    assert_eq!(saw_weights.normalized, wp_weights.normalized);
    assert!((saw_weights.normalized.iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn sample_dataset_demonstrates_different_middle_ranks() {
    let problem = recruitment_problem();
    let (_, saw_results) = saw::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();
    let (_, wp_results) = wp::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();

    let saw_order: Vec<_> = saw_results.iter().map(|row| row.alternative_code.as_str()).collect();
    let wp_order: Vec<_> = wp_results.iter().map(|row| row.alternative_code.as_str()).collect();

    assert_eq!(saw_order, vec!["A-06", "A-02", "A-05", "A-01", "A-03", "A-04"]);
    assert_eq!(wp_order, vec!["A-06", "A-05", "A-02", "A-03", "A-01", "A-04"]);
}

#[test]
fn zero_total_weight_is_rejected() {
    let problem = recruitment_problem();
    assert!(normalize_weights(&problem, &[0.0, 0.0, 0.0, 0.0]).is_err());
}

#[test]
fn negative_weight_is_rejected() {
    let problem = recruitment_problem();
    assert!(normalize_weights(&problem, &[35.0, -1.0, 20.0, 20.0]).is_err());
}

#[test]
fn all_wp_preferences_sum_to_one() {
    let problem = recruitment_problem();
    let (_, results) = wp::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();
    let total: f64 = results.iter().map(|row| row.preference).sum();
    assert!((total - 1.0).abs() < 1e-12);
}


#[test]
fn proportional_raw_weights_produce_the_same_rankings() {
    let problem = recruitment_problem();
    let (_, saw_base) = saw::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();
    let (_, saw_scaled) = saw::calculate(&problem, &[3.5, 2.5, 2.0, 2.0]).unwrap();
    let (_, wp_base) = wp::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();
    let (_, wp_scaled) = wp::calculate(&problem, &[3.5, 2.5, 2.0, 2.0]).unwrap();

    let saw_base_order: Vec<_> = saw_base.iter().map(|row| row.alternative_code.as_str()).collect();
    let saw_scaled_order: Vec<_> = saw_scaled
        .iter()
        .map(|row| row.alternative_code.as_str())
        .collect();
    let wp_base_order: Vec<_> = wp_base.iter().map(|row| row.alternative_code.as_str()).collect();
    let wp_scaled_order: Vec<_> = wp_scaled
        .iter()
        .map(|row| row.alternative_code.as_str())
        .collect();

    assert_eq!(saw_base_order, saw_scaled_order);
    assert_eq!(wp_base_order, wp_scaled_order);
}

#[test]
fn non_positive_matrix_values_are_rejected() {
    let mut problem = recruitment_problem();
    problem.alternatives[0].values[0] = 0.0;

    assert!(saw::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).is_err());
    assert!(wp::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).is_err());
}

#[test]
fn weight_vector_must_match_criterion_count() {
    let problem = recruitment_problem();
    assert!(normalize_weights(&problem, &[1.0, 2.0, 3.0]).is_err());
}

#[test]
fn non_finite_weights_are_rejected() {
    let problem = recruitment_problem();
    assert!(normalize_weights(&problem, &[35.0, f64::NAN, 20.0, 20.0]).is_err());
    assert!(normalize_weights(&problem, &[35.0, f64::INFINITY, 20.0, 20.0]).is_err());
}

#[test]
fn ties_are_ordered_deterministically_by_alternative_code() {
    let mut problem = recruitment_problem();
    let common_values = vec![10.0, 5.0, 8.0, 12.0];
    for alternative in &mut problem.alternatives {
        alternative.values.clone_from(&common_values);
    }

    let (_, saw_results) = saw::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();
    let (_, wp_results) = wp::calculate(&problem, &[35.0, 25.0, 20.0, 20.0]).unwrap();
    let expected = vec!["A-01", "A-02", "A-03", "A-04", "A-05", "A-06"];

    assert_eq!(
        saw_results.iter().map(|row| row.alternative_code.as_str()).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        wp_results.iter().map(|row| row.alternative_code.as_str()).collect::<Vec<_>>(),
        expected
    );
}
