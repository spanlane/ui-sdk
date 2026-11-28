use alloc::string::ToString;

use super::*;
use crate::foundation::{
    compose::{Slottable, project_attrs_as_child},
    shared::ScopeHandle,
};

fn progress(value: Option<f64>, max: f64) -> Progress {
    Progress::new(ScopeHandle::root("progress-test"), value, max)
}

#[test]
fn defaults_are_indeterminate() {
    let progress = progress(None, 100.0);
    let root = progress.root(None, false);
    assert_eq!(progress.state(), ProgressState::Indeterminate);
    assert_eq!(root.role, "progressbar");
    assert_eq!(root.aria_valuemin, "0");
    assert_eq!(root.aria_valuemax, "100");
    assert_eq!(root.aria_valuenow, None);
    assert_eq!(root.aria_valuetext, None);
    assert_eq!(root.data_state, "indeterminate");
    assert_eq!(root.data_value, None);
    assert_eq!(root.data_indeterminate, Some(""));
}

#[test]
fn normalizes_invalid_max_before_revalidating_value() {
    let progress = progress(Some(150.0), f64::NAN);
    assert_eq!(progress.max(), 100.0);
    assert_eq!(progress.value(), None);
    assert_eq!(
        progress.validation_issues(),
        &[
            ProgressValidation::InvalidMax,
            ProgressValidation::InvalidValue
        ]
    );
}

#[test]
fn rejects_non_finite_negative_and_out_of_range_values() {
    for value in [f64::NAN, f64::INFINITY, -1.0, 101.0] {
        let progress = progress(Some(value), 100.0);
        assert_eq!(progress.value(), None);
        assert_eq!(progress.state(), ProgressState::Indeterminate);
    }
}

#[test]
fn reports_loading_complete_and_compatibility_state() {
    let loading = progress(Some(25.0), 100.0).root(None, false);
    assert_eq!(loading.data_state, "loading");
    assert_eq!(loading.aria_valuetext.as_deref(), Some("25%"));

    let state = progress(Some(100.0), 100.0);
    assert_eq!(state.state(), ProgressState::Complete);
    assert_eq!(state.root(None, false).data_state, "complete");
    assert_eq!(state.root(None, true).data_state, "loaded");
}

#[test]
fn root_and_indicator_publish_synchronized_data_without_indicator_aria() {
    let progress = progress(Some(20.0), 80.0);
    let root = progress.root(Some("one quarter".to_string()), false);
    let indicator = progress.indicator(false);
    assert_eq!(root.data_state, indicator.data_state);
    assert_eq!(root.data_value, indicator.data_value);
    assert_eq!(root.data_max, indicator.data_max);
    assert_eq!(root.aria_valuetext.as_deref(), Some("one quarter"));
    assert_eq!(indicator.data_progress_indicator, "");
}

#[test]
fn as_child_projection_preserves_target_and_attributes() {
    let root = progress(Some(50.0), 100.0).root(None, false);
    let (target, attrs, content) =
        project_attrs_as_child(&root, "article", Slottable::new("content"));
    assert_eq!(target, "article");
    assert_eq!(attrs.role, "progressbar");
    assert_eq!(attrs.data_state, "loading");
    assert_eq!(content, "content");

    let indicator = progress(Some(50.0), 100.0).indicator(false);
    let (target, attrs, content) =
        project_attrs_as_child(&indicator, "span", Slottable::new("fill"));
    assert_eq!(target, "span");
    assert_eq!(attrs.data_progress_indicator, "");
    assert_eq!(content, "fill");
}

fn progress_range(value: Option<f64>, min: f64, max: f64) -> Progress {
    Progress::with_range(ScopeHandle::root("progress-range-test"), value, min, max)
}

#[test]
fn with_range_supports_negative_min() {
    let progress = progress_range(Some(30.0), -20.0, 80.0);
    let root = progress.root(None, false);
    assert_eq!(progress.min(), -20.0);
    assert_eq!(progress.max(), 80.0);
    assert_eq!(progress.value(), Some(30.0));
    assert_eq!(progress.percentage(), Some(50.0));
    assert_eq!(progress.min_attr(), "-20");
    assert_eq!(root.aria_valuemin, "-20");
    assert_eq!(root.min_str(), "-20");
    assert_eq!(root.aria_valuemax, "80");
    assert_eq!(root.aria_valuenow.as_deref(), Some("30"));
    assert_eq!(root.aria_valuetext.as_deref(), Some("50%"));
    assert!(progress.validation_issues().is_empty());
}

#[test]
fn with_range_supports_positive_min() {
    let progress = progress_range(Some(30.0), 10.0, 50.0);
    let root = progress.root(None, false);
    assert_eq!(progress.min(), 10.0);
    assert_eq!(progress.max(), 50.0);
    assert_eq!(progress.value(), Some(30.0));
    assert_eq!(progress.percentage(), Some(50.0));
    assert_eq!(progress.min_attr(), "10");
    assert_eq!(root.aria_valuemin, "10");
    assert_eq!(root.min_str(), "10");
    assert_eq!(root.aria_valuetext.as_deref(), Some("50%"));
    assert!(progress.validation_issues().is_empty());
}

#[test]
fn with_range_rejects_value_below_min() {
    let progress = progress_range(Some(5.0), 10.0, 50.0);
    assert_eq!(progress.min(), 10.0);
    assert_eq!(progress.max(), 50.0);
    assert_eq!(progress.value(), None);
    assert_eq!(progress.state(), ProgressState::Indeterminate);
    assert_eq!(
        progress.validation_issues(),
        &[ProgressValidation::InvalidValue]
    );
}

#[test]
fn with_range_rejects_non_finite_min() {
    for invalid_min in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let progress = progress_range(Some(25.0), invalid_min, 100.0);
        assert_eq!(progress.min(), PROGRESS_MIN);
        assert_eq!(progress.max(), 100.0);
        assert_eq!(progress.value(), Some(25.0));
        assert_eq!(
            progress.validation_issues(),
            &[ProgressValidation::InvalidMin]
        );
    }
}

#[test]
fn with_range_rejects_max_not_greater_than_min() {
    let below_default = progress_range(Some(50.0), 20.0, 20.0);
    assert_eq!(below_default.min(), 20.0);
    assert_eq!(below_default.max(), PROGRESS_DEFAULT_MAX);
    assert_eq!(below_default.value(), Some(50.0));
    assert_eq!(
        below_default.validation_issues(),
        &[ProgressValidation::InvalidMax]
    );

    let above_default = progress_range(Some(150.0), 120.0, 100.0);
    assert_eq!(above_default.min(), 120.0);
    assert_eq!(above_default.max(), 120.0 + PROGRESS_DEFAULT_MAX);
    assert!(above_default.max() > above_default.min());
    assert_eq!(above_default.value(), Some(150.0));
    assert_eq!(
        above_default.validation_issues(),
        &[ProgressValidation::InvalidMax]
    );
}

#[test]
fn with_range_normalizes_negative_zero() {
    let progress = progress_range(Some(-0.0), -0.0, 100.0);
    let root = progress.root(None, false);
    assert!(progress.min().is_sign_positive());
    assert_eq!(progress.min(), 0.0);
    assert_eq!(progress.min_attr(), "0");
    assert_eq!(root.aria_valuemin, "0");
    assert_eq!(root.min_str(), "0");
    let value = progress.value().expect("normalized zero value");
    assert!(value.is_sign_positive());
    assert_eq!(value, 0.0);
    assert_eq!(root.aria_valuenow.as_deref(), Some("0"));
    assert!(progress.validation_issues().is_empty());
}

#[test]
fn new_preserves_backward_compatibility() {
    let progress = progress(Some(25.0), 100.0);
    let root = progress.root(None, false);
    let indicator = progress.indicator(false);
    assert_eq!(progress.min(), PROGRESS_MIN);
    assert_eq!(progress.max(), 100.0);
    assert_eq!(progress.value(), Some(25.0));
    assert_eq!(progress.percentage(), Some(25.0));
    assert_eq!(progress.min_attr(), "0");
    assert_eq!(root.aria_valuemin, "0");
    assert_eq!(root.min_str(), "0");
    assert_eq!(root.data_min, "0");
    assert_eq!(indicator.data_min, "0");
    assert!(progress.validation_issues().is_empty());
}
