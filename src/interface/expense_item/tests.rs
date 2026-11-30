use super::*;
use crate::test_support::unauthorized_client;

#[tokio::test]
async fn test_expense_item() {
    let (_server, client) = unauthorized_client().await;
    assert_eq!(
        expense_item(
            &client,
            types::UUID::try_from("77f5ccdc-4226-4ff1-877e-5644d0a04522")
                .expect("uuid conversion failed")
        )
        .await
        .expect_err("expense_item retrieval did not fail on auth")
        .status(),
        Some(reqwest::StatusCode::UNAUTHORIZED),
    )
}

#[tokio::test]
async fn test_expense_items() {
    let (_server, client) = unauthorized_client().await;
    assert_eq!(
        expense_items(
            &client,
            Some(
                types::UUID::try_from("2bdab00d-86fb-46dc-ae05-7cc9c4aedc80")
                    .expect("invalid UUID")
            ),
            None,
            None,
            None,
        )
        .await
        .expect_err("expense_items retrieval did not fail on auth")
        .status(),
        Some(reqwest::StatusCode::UNAUTHORIZED),
    )
}
