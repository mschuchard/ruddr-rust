use super::*;
use crate::test_support::unauthorized_client;

#[tokio::test]
async fn test_expense_report() {
    let (_server, client) = unauthorized_client().await;
    assert_eq!(
        expense_report(
            &client,
            types::UUID::try_from("2bdab00d-86fb-46dc-ae05-7cc9c4aedc80")
                .expect("uuid conversion failed")
        )
        .await
        .expect_err("expense_report retrieval did not fail on auth")
        .status(),
        Some(reqwest::StatusCode::UNAUTHORIZED),
    )
}

#[tokio::test]
async fn test_expense_reports() {
    let (_server, client) = unauthorized_client().await;
    assert_eq!(
        expense_reports(&client, None, None, None)
            .await
            .expect_err("expense_reports retrieval did not fail on auth")
            .status(),
        Some(reqwest::StatusCode::UNAUTHORIZED),
    )
}
