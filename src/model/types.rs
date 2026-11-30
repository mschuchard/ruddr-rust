//! # Types
//!
//! `model::types` defines custom type structs with trait implementations corresponding to Ruddr API custom types.
use regex::Regex;
use serde::{Deserializer, Serialize};
use std::fmt;
use std::sync::LazyLock;

/// Aggregation of error types, which are defined as tuple variants, for type conversions.
#[derive(Debug, PartialEq)]
pub enum TypeError {
    DateError(String),
    TimestampError(String),
    TimeError(String),
    UUIDError(String),
    SlugError(String),
}

impl fmt::Display for TypeError {
    fn fmt(&self, format: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TypeError::DateError(message)
            | TypeError::TimestampError(message)
            | TypeError::TimeError(message)
            | TypeError::UUIDError(message)
            | TypeError::SlugError(message) => write!(format, "{message}"),
        }
    }
}

// static regex compilations
static DATE_VALIDATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$").unwrap());
static TIMESTAMP_VALIDATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3}Z$").unwrap()
});
static TIME_VALIDATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]{2}:[0-9]{2}$").unwrap());
static SLUG_VALIDATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z0-9-]+$").unwrap());
static UUID_VALIDATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$")
        .unwrap()
});

// generates the shared definition of a validated string custom type: the tuple struct, validating constructor, conversions to and from strings, deserialization, and display
macro_rules! validated_string_type {
    (
        $(#[$meta:meta])*
        $name:ident, $validator:ident, $error_variant:ident, $label:literal
    ) => {
        $(#[$meta])*
        #[derive(PartialEq, Eq, Debug, Clone, Serialize)]
        // public access to the type should exist, but not to the implicit constructor as users are expected to instantiate through type converters each containing an invocation to the explicit constructor
        pub struct $name(pub(super) String);

        impl $name {
            // constructor with validation used within type converters
            fn new(value: String) -> Result<Self, TypeError> {
                if $validator.is_match(&value) {
                    Ok($name(value))
                } else {
                    Err(TypeError::$error_variant(format!(
                        concat!("invalid ", $label, ": {}"),
                        value
                    )))
                }
            }
        }

        impl TryFrom<String> for $name {
            type Error = TypeError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                $name::new(value)
            }
        }

        impl TryFrom<&str> for $name {
            type Error = TypeError;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                $name::new(String::from(value))
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl<'value> From<&'value $name> for &'value str {
            fn from(value: &'value $name) -> Self {
                &value.0
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                $name::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
            }
        }

        /*impl serde::Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0)
            }
        }*/

        impl fmt::Display for $name {
            fn fmt(&self, format: &mut fmt::Formatter) -> fmt::Result {
                write!(format, "{}", self.0)
            }
        }
    };
}

validated_string_type!(
    /// Custom type for Ruddr Date type in YYYY-MM-DD format.
    /// Consumers are expected to instantiate this through type conversion, and not the implicit or explicit constructors.
    /// ```ignore
    /// Date::try_from("2028-12-31")
    /// ```
    Date, DATE_VALIDATOR, DateError, "date"
);

validated_string_type!(
    /// Custom type for Ruddr Timestamp type in YYYY-MM-DDThh:mm:ss.msZ format where "T" is literal.
    /// This is most similar to ISO 8601 extended format with milliseconds for reference.
    /// Consumers are expected to instantiate this through type conversion, and not the implicit or explicit constructors.
    /// ```ignore
    /// Timestamp::try_from("1234-56-78T12:34:56.789Z")
    /// ```
    Timestamp, TIMESTAMP_VALIDATOR, TimestampError, "timestamp"
);

validated_string_type!(
    /// Custom type for Ruddr Time type in hh:mm format.
    /// Consumers are expected to instantiate this through type conversion, and not the implicit or explicit constructors.
    /// ```ignore
    /// Time::try_from("12:34")
    /// ```
    Time, TIME_VALIDATOR, TimeError, "time"
);

validated_string_type!(
    /// Custom type for Ruddr UUID type in standard format.
    /// Consumers are expected to instantiate this through type conversion, and not the implicit or explicit constructors.
    /// ```ignore
    /// UUID::try_from("4c8d3f42-6efd-4a7e-85ca-d43164db0ab2")
    /// ```
    UUID, UUID_VALIDATOR, UUIDError, "uuid"
);

validated_string_type!(
    /// Custom type for Ruddr Slug type in standard format.
    /// Consumers are expected to instantiate this through type conversion, and not the implicit or explicit constructors.
    /// ```ignore
    /// Slug::try_from("vendor-portal")
    /// ```
    Slug, SLUG_VALIDATOR, SlugError, "slug"
);

#[cfg(test)]
mod tests;
