use super::*;
use crate::model::{project, shared};
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_client_new() {
    let client = Client::new(Some("abcdefghi123456789"), Some(120))
        .expect("client with token could not be constructed");
    println!("client: {:?}", client)
}

#[tokio::test]
async fn test_client_new_env() {
    // unsafe because tests are multi-threaded
    unsafe {
        std::env::set_var("RUDDR_TOKEN", "abcdefghi123456789");
    }
    let client =
        Client::new(None, Some(120)).expect("client with env token could not be constructed");
    println!("client: {:?}", client);

    // unsafe because tests are multi-threaded
    unsafe {
        std::env::remove_var("RUDDR_TOKEN");
    }
    assert_eq!(
        Client::new(None, Some(120)).unwrap_err().to_string(),
        "ruddr api token was not input through code or RUDDR_TOKEN environment variable",
        "attempted client build without token did not error expectedly",
    )
}

#[test]
fn test_client_new_invalid_base_url() {
    let error = Client::with_base_url(Some("abcdefghi123456789"), None, "not a url")
        .expect_err("client with invalid base url was constructed");
    assert!(matches!(error, ClientError::InvalidBaseUrl(_)));
}

#[test]
fn test_client_new_base_url_trailing_slash() {
    // missing trailing slash is normalized so that endpoints append to the path
    let client = Client::with_base_url(
        Some("abcdefghi123456789"),
        None,
        "http://127.0.0.1:8080/api",
    )
    .expect("client with token could not be constructed");
    assert_eq!(client.base_url.as_str(), "http://127.0.0.1:8080/api/");
}

// client directed at the mock server with the same path prefix as the Ruddr API
fn mock_client(server: &MockServer) -> Client {
    Client::with_base_url(
        Some("abcdefghi123456789"),
        Some(120),
        &format!("{}/api/workspace/", server.uri()),
    )
    .expect("client with token could not be constructed")
}

#[tokio::test]
async fn test_client_read() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/api/workspace/projects/095e0780-48bf-472c-8deb-2fc3ebc7d90c",
        ))
        .and(header("authorization", "Bearer abcdefghi123456789"))
        .respond_with(ResponseTemplate::new(401).set_body_string("unauthorized"))
        .expect(1)
        .mount(&server)
        .await;

    let response = mock_client(&server)
        .read::<project::Project>("projects/095e0780-48bf-472c-8deb-2fc3ebc7d90c", None)
        .await
        .expect_err("read did not fail on auth");
    assert_eq!(response.status(), Some(reqwest::StatusCode::UNAUTHORIZED));
    assert_eq!(response.body(), Some("unauthorized"));
}

#[tokio::test]
async fn test_client_read_success() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/api/workspace/roles/7ad5a34a-07b7-48e9-a760-bd220d52e354",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "7ad5a34a-07b7-48e9-a760-bd220d52e354",
            "name": "Project Manager",
        })))
        .mount(&server)
        .await;

    let entity = mock_client(&server)
        .read::<shared::Entity>("roles/7ad5a34a-07b7-48e9-a760-bd220d52e354", None)
        .await
        .expect("read did not succeed");
    assert_eq!(entity.name, "Project Manager");
}

#[tokio::test]
async fn test_client_list() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/workspace/projects"))
        .and(query_param("limit", "100"))
        .respond_with(ResponseTemplate::new(401))
        .expect(1)
        .mount(&server)
        .await;

    let response = mock_client(&server)
        .read::<project::Projects>("projects", Some(&[("limit", "100")]))
        .await
        .expect_err("list did not fail on auth");
    assert_eq!(response.status(), Some(reqwest::StatusCode::UNAUTHORIZED));
}
