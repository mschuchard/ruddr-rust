//! # Allocation
//!
//! `model::allocation` is a model for the Ruddr Allocation object. This module is not publically accessible, but the structs and members are public for reading from `interface::allocation` returns.
//! [API Documentation](https://docs.ruddr.io/api-reference/allocations/get-an-allocation.md)
use crate::model::{shared, types};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Model for Allocations used with List operations.
#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Allocations {
    pub results: Vec<Allocation>,
    pub has_more: bool,
}

/// Model for Allocation used with Read operations.
#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Allocation {
    pub id: types::UUID,
    pub resource_type_id: ResourceType,
    pub assignment_type_id: AssignmentType,
    pub start: types::Date,
    pub end: types::Date,
    pub unit: Unit,
    pub hours_per_day: Option<f64>,
    pub hours_per_week: Option<f64>,
    pub hours_per_month: Option<f64>,
    pub hours_per_allocation: Option<f64>,
    pub hours_ratio_of_capacity: Option<f64>,
    pub allocate_on_time_off_days: Option<bool>,
    pub total_hours: f64,
    pub is_billable: bool,
    pub booking_type_id: BookingType,
    pub notes: Option<String>,
    pub read_only: bool,
    pub entity: Entity,
    pub created_at: types::Timestamp,
    pub member: Option<shared::Entity>,
    pub placeholder: Option<shared::Entity>,
    pub project: Option<shared::Project>,
    pub role: Option<shared::Entity>,
    pub task: Option<shared::Entity>,
    pub time_off_type: Option<shared::Entity>,
}

// custom types: enum
#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    Member,
    Placeholder,
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum AssignmentType {
    Project,
    TimeOff,
}

impl AssignmentType {
    /// String representation of the variant, which matches its serialized snake case value used by the Ruddr API.
    pub fn as_str(&self) -> &'static str {
        match self {
            AssignmentType::Project => "project",
            AssignmentType::TimeOff => "time_off",
        }
    }
}

impl fmt::Display for AssignmentType {
    fn fmt(&self, format: &mut fmt::Formatter) -> fmt::Result {
        // delegate to the explicit string mapping instead of serializing to json and stripping the quotes
        format.write_str(self.as_str())
    }
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Day,
    Week,
    Month,
    Allocation,
    RatioOfCapacity,
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum BookingType {
    Confirmed,
    Soft,
}

#[derive(PartialEq, Deserialize, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Entity {
    Allocation,
    TimeEntry,
    Holiday,
}

#[cfg(test)]
mod tests;
