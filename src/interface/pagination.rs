//! # Pagination
//!
//! `interface::pagination` consists of the limit bounds for Ruddr API list endpoints, and a helper for retrieving every page of a list endpoint.
//! [API Documentation](https://ruddr.readme.io/reference/pagination)
use std::future::Future;

use crate::client::error::ClientError;
use crate::model::{
    allocation, client, cost, expense_item, expense_report, member, project, role, time, types,
    utilization,
};

/// Default value for limit in the list interface functions when none is specified. This is also the maximum value accepted by the Ruddr API.
pub const DEFAULT_LIMIT: u8 = 100;
/// Minimum value for limit accepted by the Ruddr API.
pub const MIN_LIMIT: u8 = 1;
/// Maximum value for limit accepted by the Ruddr API.
pub const MAX_LIMIT: u8 = 100;

// resolves the optional limit input to the query parameter value, and clamps it into the range accepted by the Ruddr API so that out-of-range inputs do not result in a request error
pub(crate) fn limit_param(limit: Option<u8>) -> String {
    let requested = limit.unwrap_or(DEFAULT_LIMIT);
    let clamped = requested.clamp(MIN_LIMIT, MAX_LIMIT);
    if clamped != requested {
        log::warn!(
            "limit {requested} is outside of {MIN_LIMIT}-{MAX_LIMIT} and was clamped to {clamped}"
        );
    }
    clamped.to_string()
}

/// A single page of results from a Ruddr API list endpoint.
pub trait Page {
    /// The model struct contained in the results of the page.
    type Item: Identified;

    /// Splits the page into its results and the `has_more` flag.
    fn into_parts(self) -> (Vec<Self::Item>, bool);
}

/// A model struct from the results of a Ruddr API list endpoint, which is identified by an id that serves as the pagination cursor.
pub trait Identified {
    fn id(&self) -> &types::UUID;
}

// implements the pagination traits for each list model struct and its item model struct, which all have identical `results`, `has_more`, and `id` fields
macro_rules! impl_pagination {
    ($($page:ty => $item:ty),+ $(,)?) => {
        $(
            impl Page for $page {
                type Item = $item;

                fn into_parts(self) -> (Vec<$item>, bool) {
                    (self.results, self.has_more)
                }
            }

            impl Identified for $item {
                fn id(&self) -> &types::UUID {
                    &self.id
                }
            }
        )+
    };
}

impl_pagination!(
    allocation::Allocations => allocation::Allocation,
    client::Clients => client::Client,
    cost::Costs => cost::Cost,
    expense_item::ExpenseItems => expense_item::ExpenseItem,
    expense_report::ExpenseReports => expense_report::ExpenseReport,
    member::Members => member::Member,
    project::Projects => project::Project,
    role::Roles => role::Role,
    time::TimeEntries => time::TimeEntry,
    utilization::Utilizations => utilization::Utilization,
);

/// Retrieves every page of a list endpoint, and returns the concatenated results. The closure is invoked with `None` for the first page, and then with the id of the last result of the previous page as the `starting_after` cursor until `has_more` is false.
/// The closure should pass the cursor to the `starting_after` parameter of the list interface function, and should not set `ending_before` as the Ruddr API treats those parameters as mutually exclusive.
/// ```ignore
/// let projects = pagination::all(|cursor| {
///     projects(&client, None, None, None, None, cursor, None, Some(100))
/// }).await?;
/// ```
pub async fn all<PageType, Fetch, Fut>(mut fetch: Fetch) -> Result<Vec<PageType::Item>, ClientError>
where
    PageType: Page,
    Fetch: FnMut(Option<types::UUID>) -> Fut,
    Fut: Future<Output = Result<PageType, ClientError>>,
{
    let mut items = Vec::new();
    let mut cursor = None;

    loop {
        let (mut page_items, has_more) = fetch(cursor.take()).await?.into_parts();
        let last_id = page_items.last().map(|item| item.id().clone());
        items.append(&mut page_items);

        match (has_more, last_id) {
            (true, Some(last_id)) => cursor = Some(last_id),
            // an empty page with has_more set cannot yield a cursor, and continuing would loop forever
            _ => return Ok(items),
        }
    }
}

#[cfg(test)]
mod tests;
