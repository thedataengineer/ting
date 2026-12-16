use super::serve_http_connection::answer_without_panic;
use super::test_shared::test_shared;
use super::{find_header, HttpResponse};

#[test]
fn rit_a_panicking_answer_becomes_a_500_that_closes_and_names_the_server() {
    let shared = test_shared();
    let (response, panicked) = answer_without_panic(&shared, || panic!("a comparator went wrong"));
    assert!(panicked);
    assert_eq!(response.status, 500);
    assert_eq!(find_header(&response.headers, "Ccting-Server-Pid"), Some("4242"));
}

#[test]
fn rit_an_answer_that_returns_passes_through_untouched() {
    let shared = test_shared();
    let (response, panicked) = answer_without_panic(&shared, || HttpResponse::empty(204));
    assert!(!panicked);
    assert_eq!(response.status, 204);
}
