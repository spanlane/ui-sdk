use alloc::{string::String, vec::Vec};

use crate::math::powi_f64;

pub const SCORE_CONTINUE_MATCH: f64 = 1.0;
pub const SCORE_SPACE_WORD_JUMP: f64 = 0.9;
pub const SCORE_NON_SPACE_WORD_JUMP: f64 = 0.8;
pub const SCORE_CHARACTER_JUMP: f64 = 0.17;
pub const SCORE_TRANSPOSITION: f64 = 0.1;

pub const PENALTY_SKIPPED: f64 = 0.999;
pub const PENALTY_CASE_MISMATCH: f64 = 0.9999;
pub const PENALTY_NOT_COMPLETE: f64 = 0.99;

#[inline]
fn is_gap_char(c: char) -> bool {
    matches!(
        c,
        '\\' | '/' | '_' | '+' | '.' | '#' | '"' | '@' | '[' | '(' | '{' | '&'
    )
}

#[inline]
fn is_space_char(c: char) -> bool {
    c.is_whitespace() || c == '-'
}

#[inline]
fn format_char(c: char) -> char {
    let lower = c.to_lowercase().next().unwrap_or(c);
    if is_space_char(lower) { ' ' } else { lower }
}

fn format_chars(chars: &[char]) -> Vec<char> {
    chars.iter().map(|&c| format_char(c)).collect()
}

fn find_char_from(haystack: &[char], needle: char, start: usize) -> Option<usize> {
    if start >= haystack.len() {
        return None;
    }
    haystack[start..]
        .iter()
        .position(|&c| c == needle)
        .map(|offset| start + offset)
}

#[allow(clippy::too_many_arguments)]
fn compute_command_score_inner(
    string: &[char],
    abbreviation: &[char],
    lower_string: &[char],
    lower_abbreviation: &[char],
    string_index: usize,
    abbreviation_index: usize,
    cols: usize,
    memoized_results: &mut [f64],
) -> f64 {
    if abbreviation_index == abbreviation.len() {
        if string_index == string.len() {
            return SCORE_CONTINUE_MATCH;
        }
        return PENALTY_NOT_COMPLETE;
    }

    if string_index == string.len() {
        return 0.0;
    }

    let memo_idx = string_index * cols + abbreviation_index;
    let cached = memoized_results[memo_idx];
    if cached >= 0.0 {
        return cached;
    }

    let abbreviation_char = lower_abbreviation[abbreviation_index];
    let mut index = find_char_from(lower_string, abbreviation_char, string_index);
    let mut high_score: f64 = 0.0;

    while let Some(idx) = index {
        let mut score = compute_command_score_inner(
            string,
            abbreviation,
            lower_string,
            lower_abbreviation,
            idx + 1,
            abbreviation_index + 1,
            cols,
            memoized_results,
        );

        if score > high_score {
            if idx == string_index {
                score *= SCORE_CONTINUE_MATCH;
            } else if idx > 0 && is_gap_char(string[idx - 1]) {
                score *= SCORE_NON_SPACE_WORD_JUMP;
                if string_index > 0 && idx - 1 > string_index {
                    let word_breaks = string[string_index..idx - 1]
                        .iter()
                        .filter(|&&c| is_gap_char(c))
                        .count();
                    if word_breaks > 0 {
                        score *= powi_f64(PENALTY_SKIPPED, word_breaks as i32);
                    }
                }
            } else if idx > 0 && is_space_char(string[idx - 1]) {
                score *= SCORE_SPACE_WORD_JUMP;
                if string_index > 0 && idx - 1 > string_index {
                    let space_breaks = string[string_index..idx - 1]
                        .iter()
                        .filter(|&&c| is_space_char(c))
                        .count();
                    if space_breaks > 0 {
                        score *= powi_f64(PENALTY_SKIPPED, space_breaks as i32);
                    }
                }
            } else {
                score *= SCORE_CHARACTER_JUMP;
                if string_index > 0 {
                    score *= powi_f64(PENALTY_SKIPPED, (idx - string_index) as i32);
                }
            }

            if string[idx] != abbreviation[abbreviation_index] {
                score *= PENALTY_CASE_MISMATCH;
            }
        }

        if abbreviation_index + 1 < lower_abbreviation.len() {
            let next_abbr = lower_abbreviation[abbreviation_index + 1];
            let prev_str = idx.checked_sub(1).and_then(|p| lower_string.get(p).copied());
            let should_transpose = (score < SCORE_TRANSPOSITION && prev_str == Some(next_abbr))
                || (next_abbr == abbreviation_char && prev_str != Some(abbreviation_char));

            if should_transpose {
                let transposed_score = compute_command_score_inner(
                    string,
                    abbreviation,
                    lower_string,
                    lower_abbreviation,
                    idx + 1,
                    abbreviation_index + 2,
                    cols,
                    memoized_results,
                );
                if transposed_score * SCORE_TRANSPOSITION > score {
                    score = transposed_score * SCORE_TRANSPOSITION;
                }
            }
        }

        if score > high_score {
            high_score = score;
        }

        index = find_char_from(lower_string, abbreviation_char, idx + 1);
    }

    memoized_results[memo_idx] = high_score;
    high_score
}

/// Pre-tokenized search query reused across all items in a filtering pass.
#[derive(Clone, Debug)]
pub(crate) struct PreparedCommandQuery {
    abbreviation: Vec<char>,
    lower_abbreviation: Vec<char>,
}

impl PreparedCommandQuery {
    pub(crate) fn new(search: &str) -> Self {
        let abbreviation: Vec<char> = search.chars().collect();
        let lower_abbreviation = format_chars(&abbreviation);
        Self {
            abbreviation,
            lower_abbreviation,
        }
    }
}

/// Reusable scratch buffers for scoring many command items against one query
/// without per-item DP table or character-buffer heap allocations.
#[derive(Clone, Debug, Default)]
pub(crate) struct ScoreScratch {
    string_chars: Vec<char>,
    lower_string: Vec<char>,
    memo: Vec<f64>,
}

impl ScoreScratch {
    pub(crate) fn score(
        &mut self,
        value: &str,
        keywords: &[String],
        query: &PreparedCommandQuery,
    ) -> f64 {
        self.string_chars.clear();
        self.lower_string.clear();

        for c in value.chars() {
            self.string_chars.push(c);
            self.lower_string.push(format_char(c));
        }
        for kw in keywords {
            self.string_chars.push(' ');
            self.lower_string.push(' ');
            for c in kw.chars() {
                self.string_chars.push(c);
                self.lower_string.push(format_char(c));
            }
        }

        if query.abbreviation.is_empty() {
            return if self.string_chars.is_empty() {
                SCORE_CONTINUE_MATCH
            } else {
                PENALTY_NOT_COMPLETE
            };
        }

        if self.string_chars.is_empty()
            || find_char_from(&self.lower_string, query.lower_abbreviation[0], 0).is_none()
        {
            return 0.0;
        }

        let cols = query.abbreviation.len();
        let needed = self.string_chars.len().saturating_mul(cols);
        self.memo.clear();
        self.memo.resize(needed, -1.0);

        compute_command_score_inner(
            &self.string_chars,
            &query.abbreviation,
            &self.lower_string,
            &query.lower_abbreviation,
            0,
            0,
            cols,
            &mut self.memo,
        )
    }
}

/// Computes a fuzzy subsequence match score in `[0.0, 1.0]` (`1.0` = exact match,
/// `0.0` = no match) across `value` and any additional `keywords`.
pub fn compute_command_score(value: &str, search: &str, keywords: &[String]) -> f64 {
    let query = PreparedCommandQuery::new(search);
    let mut scratch = ScoreScratch::default();
    scratch.score(value, keywords, &query)
}
