//! # Cost
//!
//! `interface::cost` consists of functions for interfacing with the Ruddr Cost period endpoints.
use crate::client::client;
use crate::client::error::ClientError;
use crate::interface::pagination;
use crate::model::{cost, types};

/// Retrieves a specific Ruddr Cost period object by id, and deserializes it to the corresponding model struct.
/// [API Documentation](https://docs.ruddr.io/api-reference/cost-periods/get-a-cost-period.md)
/// ```ignore
/// let cost = cost(&client, types::UUID::try_from("b3a100b0-8e71-4f39-9d96-32f11838aa8c").expect("invalid UUID")).await?;
/// ```
pub async fn cost(client: &client::Client, id: types::UUID) -> Result<cost::Cost, ClientError> {
    // retrieve cost target period
    client
        .read::<cost::Cost>(&format!("cost-periods/{id}"), None)
        .await
}

/// Retrieves the Ruddr Cost period objects by filters, and deserializes it to the corresponding vector of model structs. Default value for limit is 100, and values are clamped to the 1-100 range accepted by the Ruddr API.
/// [API Documentation](https://docs.ruddr.io/api-reference/cost-periods/list-cost-periods.md)
/// ```ignore
/// let costs = costs(
///     &client,
///     Some(types::UUID::try_from("ec5543de-3b0f-47a0-b8ef-a6e18dc4b885").expect("uuid conversion failed")),
///     None,
///     None,
///     None,
/// ).await?;
/// ```
pub async fn costs(
    client: &client::Client,
    member: Option<types::UUID>,
    starting_after: Option<types::UUID>,
    ending_before: Option<types::UUID>,
    limit: Option<u8>,
) -> Result<cost::Costs, ClientError> {
    // initialize params with limit
    let limit = pagination::limit_param(limit);
    let mut params = vec![("limit", limit.as_str())];

    // optional parameters for LIST
    if let Some(member) = &member {
        params.push(("memberId", member.into()));
    }
    if let Some(starting_after) = &starting_after {
        params.push(("startingAfter", starting_after.into()));
    }
    if let Some(ending_before) = &ending_before {
        params.push(("endingBefore", ending_before.into()));
    }

    // retrieve cost target periods
    client
        .read::<cost::Costs>("cost-periods", Some(&params))
        .await
}

#[cfg(test)]
mod tests;
