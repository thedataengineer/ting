//! Completeness follows measured delivery, including proven back-references, not a renderer flag.
use super::ExploreWantedSpan;
use crate::explore::dedup::merge_ranges;
use crate::explore::session::ExploreLineRange;
pub fn elided_wanted_spans(
    wanted: &[ExploreWantedSpan],
    delivered: &[ExploreLineRange],
) -> Vec<ExploreWantedSpan> {
    let merged = merge_ranges(delivered);
    let mut out = wanted
        .iter()
        .filter(|w| {
            w.start > 0
                && w.end >= w.start
                && !merged.iter().any(|r| r.start <= w.start && w.end <= r.end)
        })
        .cloned()
        .collect::<Vec<_>>();
    out.sort_by(|a, b| {
        b.spine
            .cmp(&a.spine)
            .then_with(|| b.importance.total_cmp(&a.importance))
            .then(a.start.cmp(&b.start))
    });
    out
}
