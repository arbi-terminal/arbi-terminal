use rust_decimal::Decimal;

/// Points shown on opening and after a reset; more are loaded, for room to
/// pan left.
const INITIAL_VISIBLE: usize = 300;
/// Zooming in stops at this many points.
const MIN_VISIBLE: usize = 10;
/// A lone point's distance from each edge, in point widths.
const SINGLE_POINT_MARGIN: f64 = 0.5;

/// What the plot shows: a span of point indices and the value range.
///
/// The span is fractional, so panning is smooth rather than a point at a
/// time; it is geometry, not a price, hence `f64`. Values stay `Decimal`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Viewport {
    /// Point indices at the plot's left and right edges; a point sits at its index.
    start: f64,
    end: f64,
    /// `None` fits the visible points; `Some` is the user's own range.
    values: Option<(Decimal, Decimal)>,
}

impl Viewport {
    /// The latest `INITIAL_VISIBLE` of `len` points, values fitted. A single
    /// point sits in the middle, not cut by the right edge.
    pub(super) fn reset(len: usize) -> Self {
        if len < 2 {
            return Self {
                start: -SINGLE_POINT_MARGIN,
                end: SINGLE_POINT_MARGIN,
                values: None,
            };
        }
        let end = last(len);
        Self {
            start: end - span_of(INITIAL_VISIBLE).min(max_span(len)),
            end,
            values: None,
        }
    }

    pub(super) fn start(&self) -> f64 {
        self.start
    }

    pub(super) fn end(&self) -> f64 {
        self.end
    }

    pub(super) fn span(&self) -> f64 {
        self.end - self.start
    }

    pub(super) fn values(&self) -> Option<(Decimal, Decimal)> {
        self.values
    }

    /// Indices of the points between the edges, and one more on each side, so
    /// the line runs on to the edges. `None` if nothing is there.
    pub(super) fn drawn(&self, len: usize) -> Option<std::ops::Range<usize>> {
        let first = (self.start.floor() - 1.).max(0.) as usize;
        let after = ((self.end.ceil() + 2.).max(0.) as usize).min(len);
        (first < after).then_some(first..after)
    }

    /// Indices of the points between the edges, both included.
    pub(super) fn inside(&self, len: usize) -> Option<std::ops::RangeInclusive<usize>> {
        let first = self.start.ceil().max(0.) as usize;
        let last = (self.end.floor().max(0.) as usize).min(len.checked_sub(1)?);
        (first <= last).then_some(first..=last)
    }

    /// Less than one visible span of history is left of the view: time to load
    /// older points, before the user reaches the edge.
    pub(super) fn is_near_start(&self) -> bool {
        self.start < self.span()
    }

    /// The same picture after `points` older points were put in front.
    pub(super) fn shifted(self, points: usize) -> Self {
        let points = points as f64;
        Self {
            start: self.start + points,
            end: self.end + points,
            ..self
        }
    }

    /// `len` points, the last one just added: a view showing the previous
    /// last point moves along with it, any other stays where it was.
    /// Starting from a single point, the view resets so both points show.
    pub(super) fn appended(self, len: usize) -> Self {
        if len <= 2 {
            return Self {
                values: self.values,
                ..Self::reset(len)
            };
        }
        // Half a point of slack: float error may leave the edge just short of it.
        if self.end > last(len - 1) - 0.5 {
            self.shifted(1)
        } else {
            self
        }
    }

    /// Moved by `points` (negative is older), kept within the loaded points.
    /// Fewer than two points have no time to move along: only the values stay.
    pub(super) fn pan(self, points: f64, len: usize) -> Self {
        if len < 2 {
            return Self {
                values: self.values,
                ..Self::reset(len)
            };
        }
        let span = self.span();
        // `max` / `min`, not `clamp`: it panics when float error puts the
        // bounds the wrong way round.
        let start = (self.start + points)
            .min(last(len) - span)
            .max(last(len) - max_span(len));
        Self {
            start,
            end: start + span,
            ..self
        }
    }

    /// The same span, its right edge on the last point, values fitted: a range
    /// picked for another stretch of time may miss the latest values. The edge
    /// is set, not panned to: float error could leave it short of the point.
    pub(super) fn to_latest(self, len: usize) -> Self {
        if len < 2 {
            return Self::reset(len);
        }
        let span = self.span().min(max_span(len));
        Self {
            start: last(len) - span,
            end: last(len),
            values: None,
        }
    }

    /// The span times `factor`, with the index `anchor` where it was.
    pub(super) fn zoom_time(self, factor: f64, anchor: f64, len: usize) -> Self {
        let span = self.span();
        let new_span = (span * factor).min(max_span(len)).max(min_span(len));
        let share = ((anchor - self.start) / span).clamp(0., 1.);
        let start = anchor - new_span * share;
        Self {
            start,
            end: start + new_span,
            ..self
        }
        .pan(0., len)
    }

    /// The value range times `factor`, with the value `anchor` where it was.
    /// `current` is the range shown now. Unchanged on overflow or if the range
    /// would vanish.
    pub(super) fn zoom_values(
        self,
        factor: Decimal,
        anchor: Decimal,
        current: (Decimal, Decimal),
    ) -> Self {
        let zoomed = || {
            let (min, max) = current;
            let low = anchor.checked_sub(min)?.checked_mul(factor)?;
            let high = max.checked_sub(anchor)?.checked_mul(factor)?;
            let range = (anchor.checked_sub(low)?, anchor.checked_add(high)?);
            (range.0 < range.1).then_some(range)
        };
        match zoomed() {
            Some(range) => Self {
                values: Some(range),
                ..self
            },
            None => self,
        }
    }

    /// `current`, the range shown now, moved by `share` of its size and kept
    /// as the user's own. Positive moves it up, as a drag down on the screen
    /// does: the line follows the hand. Unchanged on overflow.
    pub(super) fn pan_values(self, share: Decimal, current: (Decimal, Decimal)) -> Self {
        let moved = || {
            let (min, max) = current;
            let delta = max.checked_sub(min)?.checked_mul(share)?;
            Some((min.checked_add(delta)?, max.checked_add(delta)?))
        };
        match moved() {
            Some(range) => Self {
                values: Some(range),
                ..self
            },
            None => self,
        }
    }

    /// Values fitted to the points between the edges again.
    pub(super) fn fit_values(self) -> Self {
        Self {
            values: None,
            ..self
        }
    }

    /// `start..end` and `values`, as a drawn frame asks; a span narrower than
    /// the zoom allows widens around its middle. Unchanged if `min >= max`.
    pub(super) fn zoom_to(
        self,
        (start, end): (f64, f64),
        (min, max): (Decimal, Decimal),
        len: usize,
    ) -> Self {
        if min >= max {
            return self;
        }
        let (mut start, mut end) = (start.min(end), start.max(end));
        let min_span = min_span(len);
        if end - start < min_span {
            let middle = (start + end) / 2.;
            (start, end) = (middle - min_span / 2., middle + min_span / 2.);
        }
        Self {
            start,
            end,
            values: Some((min, max)),
        }
        .pan(0., len)
    }
}

fn last(len: usize) -> f64 {
    len.saturating_sub(1) as f64
}

/// The span over `points` points, at least 1 so a single point has a width.
fn span_of(points: usize) -> f64 {
    (points.saturating_sub(1) as f64).max(1.)
}

/// All loaded points.
fn max_span(len: usize) -> f64 {
    span_of(len)
}

fn min_span(len: usize) -> f64 {
    span_of(MIN_VISIBLE).min(max_span(len))
}
