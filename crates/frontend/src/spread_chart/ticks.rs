use rust_decimal::Decimal;

/// A guard against a range no step can cover in a sane number of ticks.
const MAX_TICKS: usize = 50;
const STEPS: [u32; 3] = [1, 2, 5];

/// Round values within `min..=max`, about `count` of them, a step of 1, 2 or
/// 5 × 10ⁿ apart, and how many decimals the step needs. Empty on overflow.
pub(super) fn value_ticks(min: Decimal, max: Decimal, count: u32) -> (Vec<Decimal>, u32) {
    let Some(step) = step(min, max, count) else {
        return (Vec::new(), 0);
    };
    let decimals = step.normalize().scale();
    let Some(first) = min
        .checked_div(step)
        .map(|steps| steps.ceil())
        .and_then(|steps| steps.checked_mul(step))
    else {
        return (Vec::new(), 0);
    };
    let ticks = std::iter::successors(Some(first), |tick| tick.checked_add(step))
        .take_while(|tick| *tick <= max)
        .take(MAX_TICKS)
        .collect();
    (ticks, decimals)
}

/// The smallest 1, 2 or 5 × 10ⁿ at least `(max − min) / count`.
fn step(min: Decimal, max: Decimal, count: u32) -> Option<Decimal> {
    let raw = max
        .checked_sub(min)?
        .checked_div(Decimal::from(count.max(1)))?;
    if raw <= Decimal::ZERO {
        return None;
    }
    let ten = Decimal::TEN;
    // The power of ten at most `raw`; `Decimal` has at most 28 digits either way.
    let mut power = Decimal::ONE;
    for _ in 0..Decimal::MAX_SCALE {
        match power.checked_mul(ten) {
            Some(next) if next <= raw => power = next,
            _ => break,
        }
    }
    for _ in 0..Decimal::MAX_SCALE {
        if power <= raw {
            break;
        }
        power = power.checked_div(ten)?;
    }
    STEPS
        .iter()
        .chain(&[10])
        .filter_map(|multiple| power.checked_mul(Decimal::from(*multiple)))
        .find(|step| *step >= raw)
}

/// Point indices for about `count` labels between `start` and `end`, a whole
/// number of steps from the point `origin`, so they stay on the same points
/// while the plot pans and while points are added in front.
pub(super) fn index_ticks(
    start: f64,
    end: f64,
    count: usize,
    len: usize,
    origin: usize,
) -> Vec<usize> {
    let span = end - start;
    if count == 0 || span <= 0. || len == 0 {
        return Vec::new();
    }
    let step = (span / count as f64).ceil().max(1.);
    let origin = origin as f64;
    let first = (origin + ((start.max(0.) - origin) / step).ceil() * step).max(0.) as usize;
    let last = end.min((len - 1) as f64).floor().max(0.) as usize;
    (first..=last).step_by(step as usize).collect()
}
