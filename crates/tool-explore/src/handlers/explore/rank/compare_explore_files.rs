use super::ExploreFileGroup;

pub(crate) fn compare_explore_files(
    a: &ExploreFileGroup,
    b: &ExploreFileGroup,
    pinned: &[String],
    max_graph: f64,
    multiterm: bool,
) -> std::cmp::Ordering {
    let pins = b.meta.pinned.cmp(&a.meta.pinned);
    if !pins.is_eq() {
        return pins;
    }
    if a.meta.pinned {
        return pinned
            .iter()
            .position(|p| p == &a.path)
            .cmp(&pinned.iter().position(|p| p == &b.path));
    }
    let named = b.meta.named.cmp(&a.meta.named);
    if !named.is_eq() {
        return named;
    }
    let corr = |f: &ExploreFileGroup| {
        multiterm && f.meta.term_hits >= 2 && (f.meta.entry || f.meta.central)
    };
    let c = corr(b).cmp(&corr(a));
    if !c.is_eq() {
        return c;
    }
    // Scores within 1% of the best count as tied. Compare the nearest band of that width, not the pairwise gap: a gap test
    // is not transitive (a~b, b~c, a!~c) and the standard sort panics on such an order.
    let band = |f: &ExploreFileGroup| {
        let step = max_graph * 0.01;
        if step > 0.0 { (f.meta.graph_score / step).round() } else { f.meta.graph_score }
    };
    let bands = band(b).total_cmp(&band(a));
    if !bands.is_eq() {
        return bands;
    }
    b.meta
        .term_hits
        .cmp(&a.meta.term_hits)
        .then(a.meta.low_value.cmp(&b.meta.low_value))
        .then(a.meta.generated.cmp(&b.meta.generated))
        .then(b.meta.score.total_cmp(&a.meta.score))
        .then(b.nodes.len().cmp(&a.nodes.len()))
}
