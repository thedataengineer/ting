use super::compare_explore_files::compare_explore_files;
use super::ExploreFileGroup;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::explore::diagnostics::ExploreCandidateMeta;
use ::tool_support::project::test_project::node;
use std::cmp::Ordering;

fn file(path: &str, meta: ExploreCandidateMeta) -> ExploreFileGroup {
    ExploreFileGroup {
        path: path.into(),
        nodes: Vec::new(),
        meta,
    }
}

fn meta() -> ExploreCandidateMeta {
    ExploreCandidateMeta::default()
}

fn with_nodes(n: usize) -> Vec<Node> {
    (0..n)
        .map(|i| {
            node(
                &format!("n{i}"),
                NodeKind::Function,
                "src/x.ts",
                Language::Typescript,
            )
        })
        .collect()
}

#[test]
fn pinned_files_follow_the_pin_order_and_outrank_unpinned_ones() {
    let order = ["src/b.ts".to_string(), "src/a.ts".to_string()];
    let pinned_a = file(
        "src/a.ts",
        ExploreCandidateMeta {
            pinned: true,
            ..meta()
        },
    );
    let pinned_b = file(
        "src/b.ts",
        ExploreCandidateMeta {
            pinned: true,
            ..meta()
        },
    );
    let plain = file("src/c.ts", meta());
    assert_eq!(
        compare_explore_files(&pinned_a, &pinned_b, &order, 1.0, true),
        Ordering::Greater
    );
    assert_eq!(
        compare_explore_files(&pinned_a, &plain, &order, 1.0, true),
        Ordering::Less
    );
}

#[test]
fn a_named_file_comes_before_an_unnamed_one() {
    let named = file(
        "src/a.ts",
        ExploreCandidateMeta {
            named: true,
            ..meta()
        },
    );
    let unnamed = file("src/b.ts", meta());
    assert_eq!(
        compare_explore_files(&named, &unnamed, &[], 1.0, true),
        Ordering::Less
    );
}

#[test]
fn a_corroborated_file_comes_first_only_while_multiterm_is_on() {
    let corroborated = file(
        "src/a.ts",
        ExploreCandidateMeta {
            term_hits: 2,
            entry: true,
            ..meta()
        },
    );
    let plain = file(
        "src/b.ts",
        ExploreCandidateMeta {
            term_hits: 2,
            ..meta()
        },
    );
    assert_eq!(
        compare_explore_files(&corroborated, &plain, &[], 1.0, true),
        Ordering::Less
    );
    assert_eq!(
        compare_explore_files(&corroborated, &plain, &[], 1.0, false),
        Ordering::Equal
    );
}

#[test]
fn graph_mass_decides_only_when_it_differs_by_more_than_one_percent_of_the_maximum() {
    let high = file(
        "src/a.ts",
        ExploreCandidateMeta {
            graph_score: 12.0,
            ..meta()
        },
    );
    let mid = file(
        "src/b.ts",
        ExploreCandidateMeta {
            graph_score: 10.0,
            ..meta()
        },
    );
    let near = file(
        "src/c.ts",
        ExploreCandidateMeta {
            graph_score: 9.5,
            ..meta()
        },
    );
    let base = file(
        "src/d.ts",
        ExploreCandidateMeta {
            graph_score: 10.0,
            ..meta()
        },
    );
    assert_eq!(
        compare_explore_files(&high, &mid, &[], 100.0, true),
        Ordering::Less
    );
    assert_eq!(
        compare_explore_files(&base, &near, &[], 100.0, true),
        Ordering::Equal
    );
}

#[test]
fn ties_break_on_term_hits_then_low_value_then_generated_then_score_then_node_count() {
    let many_hits = file(
        "src/a.ts",
        ExploreCandidateMeta {
            term_hits: 3,
            ..meta()
        },
    );
    let one_hit = file(
        "src/b.ts",
        ExploreCandidateMeta {
            term_hits: 1,
            ..meta()
        },
    );
    assert_eq!(
        compare_explore_files(&many_hits, &one_hit, &[], 1.0, true),
        Ordering::Less
    );

    let kept = file("src/a.ts", meta());
    let low = file(
        "src/b.ts",
        ExploreCandidateMeta {
            low_value: true,
            ..meta()
        },
    );
    assert_eq!(
        compare_explore_files(&kept, &low, &[], 1.0, true),
        Ordering::Less
    );

    let authored = file("src/a.ts", meta());
    let generated = file(
        "src/b.ts",
        ExploreCandidateMeta {
            generated: true,
            ..meta()
        },
    );
    assert_eq!(
        compare_explore_files(&authored, &generated, &[], 1.0, true),
        Ordering::Less
    );

    let scored = file(
        "src/a.ts",
        ExploreCandidateMeta {
            score: 5.0,
            ..meta()
        },
    );
    let higher = file(
        "src/b.ts",
        ExploreCandidateMeta {
            score: 9.0,
            ..meta()
        },
    );
    assert_eq!(
        compare_explore_files(&scored, &higher, &[], 1.0, true),
        Ordering::Greater
    );

    let mut wide = file("src/a.ts", meta());
    wide.nodes = with_nodes(1);
    let mut wider = file("src/b.ts", meta());
    wider.nodes = with_nodes(2);
    assert_eq!(
        compare_explore_files(&wide, &wider, &[], 1.0, true),
        Ordering::Greater
    );
}

fn scored(path: &str, graph_score: f64, term_hits: usize) -> ExploreFileGroup {
    file(
        path,
        ExploreCandidateMeta {
            graph_score,
            term_hits,
            ..meta()
        },
    )
}

#[test]
fn rit_graph_scores_inside_the_tolerance_never_make_the_order_circular() {
    // Tolerance is 1% of max_graph = 1.0: a~b and b~c fall through to term hits, a vs c is decided by score.
    let (a, b, c) = (scored("a", 0.0, 3), scored("b", 0.6, 2), scored("c", 1.2, 1));
    let cmp = |x: &ExploreFileGroup, y: &ExploreFileGroup| compare_explore_files(x, y, &[], 100.0, false);
    for (x, y, z) in [(&a, &b, &c), (&b, &c, &a), (&c, &a, &b)] {
        let circular = cmp(x, y) == Ordering::Less && cmp(y, z) == Ordering::Less && cmp(x, z) != Ordering::Less;
        assert!(!circular, "{} < {} < {} but not {} < {}", x.path, y.path, z.path, x.path, z.path);
    }
}

#[test]
fn rit_scores_in_the_same_band_tie_and_scores_a_band_apart_rank_by_score() {
    // Band width is 1.0 (1% of 100): 10.2 and 10.4 share band 10, 11.2 is band 11.
    let cmp = |x: f64, y: f64| compare_explore_files(&scored("x", x, 0), &scored("y", y, 0), &[], 100.0, false);
    assert_eq!(cmp(10.2, 10.4), Ordering::Equal);
    assert_eq!(cmp(11.2, 10.4), Ordering::Less);
    assert_eq!(cmp(10.4, 11.2), Ordering::Greater);
}
