//! What the client sends.

use super::*;

#[tokio::test]
async fn authorization_header_is_sent_per_request() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .and(header_exists("authorization"))
        .respond_with(json_response(r#"{"data":{"nodes":[]}}"#))
        .expect(1)
        .mount(&server)
        .await;
    let result = client_against(&server).check(&ids(&["PR_1"])).await;
    assert!(result.unwrap().is_empty());
}

#[tokio::test]
async fn empty_id_lists_make_no_request() {
    let server = MockServer::start().await;
    let client = client_against(&server);
    assert!(client.check(&[]).await.unwrap().is_empty());
    assert!(client.fetch(&[]).await.unwrap().is_empty());
}

#[tokio::test]
async fn request_bodies_use_ids_as_variables_and_never_mutate() {
    let server = MockServer::start().await;
    let bodies = Arc::new(Mutex::new(Vec::new()));
    for (marker, fixture) in [
        ("query Pulse", PULSE),
        ("query Details", DETAIL),
        ("query Discover", DISCOVER_EMPTY),
        ("query OpenPullRequests", REPOSITORIES),
    ] {
        let captured = Arc::clone(&bodies);
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_string_contains(marker))
            .respond_with(move |request: &Request| {
                captured
                    .lock()
                    .unwrap()
                    .push(String::from_utf8(request.body.clone()).unwrap());
                json_response(fixture)
            })
            .mount(&server)
            .await;
    }
    let client = client_against(&server);
    let _ = client.check(&ids(&["PR_1", "PR_2"])).await.unwrap();
    let _ = client.fetch(&ids(&["PR_1", "PR_2"])).await.unwrap();
    let _ = client
        .discover(&[("acme".into(), "web".into())])
        .await
        .unwrap();
    let bodies = bodies.lock().unwrap();
    assert_eq!(bodies.len(), 4);
    for raw in bodies.iter() {
        let body: Value = serde_json::from_str(raw).unwrap();
        let query = body["query"].as_str().unwrap();
        assert!(!query.to_ascii_lowercase().contains("mutation"));
        if query.contains("query Pulse") || query.contains("query Details") {
            assert_eq!(ids_from_body(&body), vec!["PR_1", "PR_2"]);
            assert!(!query.contains("PR_1"));
        }
        if query.contains("query OpenPullRequests") {
            assert_eq!(body["variables"]["owner0"], json!("acme"));
            assert_eq!(body["variables"]["name0"], json!("web"));
        }
    }
}
