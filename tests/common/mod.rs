use ruddr::client::client::Client;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

// mock server that responds to every request with a 401, and a client directed at it; the server is returned so that it remains alive for the duration of the calling test
pub async fn unauthorized_client() -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let client = Client::with_base_url(
        Some("abcdefghi123456789"),
        None,
        &format!("{}/api/workspace/", server.uri()),
    )
    .expect("client with token could not be constructed");
    (server, client)
}
