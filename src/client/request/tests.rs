use super::*;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// base url identical to the default for the Ruddr API
fn base_url() -> Url {
    Url::parse("https://www.ruddr.io/api/workspace/").expect("failed to parse URL")
}

#[test]
fn test_request_new_params() {
    assert_eq!(
        Request::new(&base_url(), "endpoint", Some(&[("foo", "bar")])).url,
        Url::parse("https://www.ruddr.io/api/workspace/endpoint?foo=bar")
            .expect("failed to parse URL")
    )
}

#[test]
fn test_request_new_empty_params() {
    assert_eq!(
        Request::new(&base_url(), "endpoint", None).url,
        Url::parse("https://www.ruddr.io/api/workspace/endpoint").expect("failed to parse URL")
    )
}

#[test]
fn test_request_new_custom_base_url() {
    assert_eq!(
        Request::new(
            &Url::parse("http://127.0.0.1:8080/proxy/").expect("failed to parse URL"),
            "endpoint",
            None
        )
        .url,
        Url::parse("http://127.0.0.1:8080/proxy/endpoint").expect("failed to parse URL")
    )
}

#[test]
#[should_panic(expected = "endpoint must not be empty")]
fn test_request_new_empty_endpoint_error() {
    Request::new(&base_url(), "", Some(&[("foo", "bar")]));
}

#[tokio::test]
async fn test_request_get() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/api/workspace/projects/095e0780-48bf-472c-8deb-2fc3ebc7d90c",
        ))
        .respond_with(ResponseTemplate::new(401))
        .expect(1)
        .mount(&server)
        .await;

    let client = reqwest::Client::builder()
        .build()
        .expect("client with env token could not be constructed");
    let base_url =
        Url::parse(&format!("{}/api/workspace/", server.uri())).expect("failed to parse URL");
    let request = Request::new(
        &base_url,
        "projects/095e0780-48bf-472c-8deb-2fc3ebc7d90c",
        None,
    );
    let response = request
        .get(&client)
        .await
        .expect("request transmission failed to receive a response");
    println!("response: {:?}", response);
    assert_eq!(
        response.status(),
        reqwest::StatusCode::UNAUTHORIZED,
        "the response did not return expected 401 status",
    )
}
