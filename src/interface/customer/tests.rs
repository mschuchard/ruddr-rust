use super::*;
use crate::test_support::unauthorized_client;

#[tokio::test]
async fn test_customer() {
    let (_server, client) = unauthorized_client().await;
    assert_eq!(
        customer(
            &client,
            model::types::UUID::try_from("4cacdf11-71d1-4fbb-90ee-b091803581b0")
                .expect("uuid conversion failed")
        )
        .await
        .expect_err("client retrieval did not fail on auth")
        .status(),
        Some(reqwest::StatusCode::UNAUTHORIZED),
    )
}

#[tokio::test]
async fn test_clients() {
    let (_server, client) = unauthorized_client().await;
    assert_eq!(
        clients(&client, Some("JOE"), None, None, None)
            .await
            .expect_err("clients retrieval did not fail on auth")
            .status(),
        Some(reqwest::StatusCode::UNAUTHORIZED),
    )
}
