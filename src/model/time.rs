//! # Time
//!
//! `model::time` is a model for the Ruddr Time Entry object. This module is not publically accessible, but the structs and members are public for reading from `interface::time` returns.
//! [API Documentation](https://docs.ruddr.io/api-reference/time-entries/get-a-time-entry.md)
use crate::model::{shared, types};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Model for TimeEntries used with List operations.
#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntries {
    pub results: Vec<TimeEntry>,
    pub has_more: bool,
}

/// Model for TimeEntry used with Read operations.
#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntry {
    pub id: types::UUID,
    pub type_id: Type,
    pub status_id: shared::Status,
    pub client_status_id: Option<ClientStatus>,
    pub date: types::Date,
    pub minutes: i64,
    pub timer_started_at: Option<types::Timestamp>,
    pub notes: Option<String>,
    pub is_billable: bool,
    pub invoiced: bool,
    pub rate_currency: Option<String>,
    pub rate: Option<f64>,
    pub cost_currency: Option<String>,
    pub cost_per_hour: Option<f64>,
    pub created_at: types::Timestamp,
    pub start_time: Option<types::Time>,
    pub end_time: Option<types::Time>,
    pub member: shared::Entity,
    pub project: Option<shared::Project>,
    pub role: Option<shared::Entity>,
    pub task: Option<shared::Entity>,
    pub time_off_type: Option<shared::Entity>,
    pub timesheet: Option<Timesheet>,
    pub invoice: Option<Invoice>,
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Invoice {
    pub id: types::UUID,
    pub number: String,
    pub line: Option<Line>,
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub id: types::UUID,
    pub number: i64,
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Timesheet {
    pub id: types::UUID,
    pub submitted_on: types::Timestamp,
}

// custom types: enum
#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    ProjectTime,
    TimeOff,
}

impl Type {
    /// String representation of the variant, which matches its serialized snake case value used by the Ruddr API.
    pub fn as_str(&self) -> &'static str {
        match self {
            Type::ProjectTime => "project_time",
            Type::TimeOff => "time_off",
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, format: &mut fmt::Formatter) -> fmt::Result {
        // delegate to the explicit string mapping instead of serializing to json and stripping the quotes
        format.write_str(self.as_str())
    }
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ClientStatus {
    NotCreated,
    PendingApproval,
    Approved,
    Rejected,
}

#[cfg(test)]
mod tests;
