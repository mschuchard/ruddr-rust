pub mod client {
    pub mod client;
    pub mod error;
    mod request;
}
pub mod interface {
    pub mod allocation;
    pub mod cost;
    pub mod customer;
    pub mod expense_item;
    pub mod expense_report;
    pub mod member;
    pub mod pagination;
    pub mod project;
    pub mod role;
    pub mod time;
    pub mod utilization;
}
pub mod model {
    pub mod allocation;
    pub mod client;
    pub mod cost;
    pub mod expense_item;
    pub mod expense_report;
    pub mod member;
    pub mod project;
    pub mod role;
    pub mod shared;
    pub mod time;
    pub mod types;
    pub mod utilization;
}
#[cfg(test)]
mod test_support;
