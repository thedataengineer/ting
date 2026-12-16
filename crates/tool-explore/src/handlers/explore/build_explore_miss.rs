//! A successful lexical miss explains its evidence; failed graph/search reads remain failures.
use super::{
    gather::{explore_query_tokens, is_identifier_shaped_token, ExploreGather},
    not_in_index_note::not_in_index_note,
};
use ::graph::graph::reader::GraphReader;
use ::tool_support::folder::outside_folder_text;
use ::tool_support::project::IndexedProject;
use ::store::IndexCompletion;
use ::search::search::js_length;
pub(crate) fn build_explore_miss(
    project: &IndexedProject,
    gather: &ExploreGather,
) -> Result<String, String> {
    // A miss read from an index whose last job did not finish is not proof the code is absent: say so on the
    // first line, where an agent stops reading. The state lines below stay as they are.
    // An unreadable state counts as unfinished: the miss answer must not fail because the state read did.
    let unfinished = project
        .graph()
        .store()
        .completion()
        .map_or(true, |completion| completion != IndexCompletion::Complete);
    let mut text = format!("No relevant code found for \"{}\"", gather.query);
    if unfinished {
        text.push_str(" (the index is still building or did not finish, so this is not a confirmed miss)");
    }
    if !gather.unresolved_paths.is_empty() {
        text.push_str(&format!(
            " (no indexed file uniquely matches {})",
            list(&gather.unresolved_paths, usize::MAX)
        ));
    }
    if !gather.outside_paths.is_empty() {
        text.push('.');
    }
    for path in &gather.outside_paths {
        text.push_str(&format!(" {}", outside_folder_text(path)));
    }
    text.push_str(
        "\n\nExplore matches symbol/file names and indexed code words lexically, not by meaning.",
    );
    let node_count = project.graph().node_count();
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    if node_count == 0 {
        text.push_str(if unfinished {
            "\nNothing is indexed yet."
        } else {
            "\nThis project has nothing indexed."
        });
        return Ok(text);
    }
    let miss = project.explore_miss_diagnostics(&gather.match_query)?;
    text.push_str("\nChecked indexed names, signatures, docstrings (FTS prefixes) and live name segments; not all source text.");
    if miss.limited {
        text.push_str("\nWord check limited to 16 words of at most 64 characters.");
    }
    text.push_str(&format!(
        "\nNo lexical matches for checked words: {}.",
        if miss.unmatched.is_empty() {
            "(none)".into()
        } else {
            list(&miss.unmatched, 250)
        }
    ));
    if !miss.matched.is_empty() {
        text.push_str(&format!("\nMatched indexed words: {}; these did not yield a relevant result after filtering/scoring.", list(&miss.matched, 200)));
    }
    if miss.candidates.is_empty() {
        text.push_str("\nNo shared-word symbol candidates found; retry explore with literal symbol/file names or code terms.");
    } else {
        text.push_str(&format!("\nCandidates to retry with explore (shared words, not confirmed answers): {}", list(&miss.candidates, 350)));
    }
    let named = explore_query_tokens(&gather.match_query)?
        .into_iter()
        .filter(|t| is_identifier_shaped_token(t))
        .collect::<Vec<_>>();
    let unseen = project.unseen_explore_names(&named)?;
    if !unseen.is_empty() {
        text.push_str(&format!("\n\n{}", not_in_index_note(&unseen, false)));
    }
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    Ok(text)
}
fn list(words: &[String], cap: usize) -> String {
    let mut kept = Vec::new();
    for word in words {
        let mut next = kept.clone();
        next.push(format!("`{word}`"));
        if js_length(&next.join(", ")) > cap {
            break;
        }
        kept = next;
    }
    let text = kept.join(", ");
    if kept.len() < words.len() {
        format!("{text} …")
    } else {
        text
    }
}
