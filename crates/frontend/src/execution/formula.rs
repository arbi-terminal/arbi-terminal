use std::{collections::HashSet, ops::Range};

use gpui_kit::component::input::{InlineToken, InputContent};
use tracing::warn;

const OPEN: &str = "{{";
const CLOSE: &str = "}}";

/// Each `{{X}}` of the formula, left to right: the range of the whole
/// `{{X}}`, and `X`. `X` is not empty and has no braces.
fn ticker_spans(formula: &str) -> Vec<(Range<usize>, &str)> {
    let mut spans = Vec::new();
    let mut from = 0;
    while let Some(start) = formula[from..].find(OPEN).map(|ix| from + ix) {
        let inner_start = start + OPEN.len();
        let Some(inner_end) = formula[inner_start..]
            .find(CLOSE)
            .map(|ix| inner_start + ix)
        else {
            break;
        };
        let ticker = &formula[inner_start..inner_end];
        if ticker.is_empty() || ticker.contains(['{', '}']) {
            // `{{{A}}`: the match may start at a later brace.
            from = start + 1;
            continue;
        }
        let end = inner_end + CLOSE.len();
        spans.push((start..end, ticker));
        from = end;
    }
    spans
}

/// The formula as its field shows it: a ticker of `tickers` is a chip, any
/// other `{{X}}` stays text.
pub(super) fn formula_content(formula: &str, tickers: &HashSet<&str>) -> InputContent {
    ticker_spans(formula)
        .into_iter()
        .filter(|(_, ticker)| tickers.contains(ticker))
        .fold(
            InputContent::new(formula.to_owned()),
            |content, (range, ticker)| {
                let token = InlineToken::new(ticker.to_owned(), formula[range.clone()].to_owned())
                    .with_label(ticker.to_owned());
                match content.clone().with_token(range, token) {
                    Ok(content) => content,
                    Err(error) => {
                        warn!(%error, ticker, "formula ticker left as text");
                        content
                    }
                }
            },
        )
}
