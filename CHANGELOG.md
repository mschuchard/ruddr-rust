### 1.3.0 (Next)
- Safely encode query parameters during requests.
- Fix reversed `start_date` and `end_date` parameters in `allocations` interface.
- Add `modified_at_after`, `modified_at_on_after`, `modified_at_before`, and `modified_at_on_before` filters to `time_entries` and `allocations` interfaces.
- Add `project`, `start_before`, and `end_after` filters to `allocations` interface.
- Improve date and time validation.
- Add timeout parameter to the `client` constructor.
- Add `ClientError` type for client constructor and request errors.
- Add `Client::with_base_url` constructor to direct a client at a custom API base URL (e.g. mock servers or proxies).
- Add `as_str` method to `allocation::AssignmentType`, `time::Type`, and `project::Status`.
- Add `interface::pagination` module with `all` helper to retrieve every page of a list endpoint, and `DEFAULT_LIMIT`, `MIN_LIMIT`, and `MAX_LIMIT` constants.
- Clamp `limit` parameter to the 1-100 range accepted by the Ruddr API.
- Fix `member::AvailabilityPeriod` `hours_per_day` type to `f64` to support fractional hours.

### 1.2.0
- Move `enums` back to respective models because `enum` now generally `pub`.
- Add optional `limit` parameter to interface functions instead of hardcoded to 100.

### 1.1.3
- Update models and interfaces for API changes.

### 1.1.2
- Add error type for custom type conversion errors.
- Leverage `reqwest::Error` type for client errors.

### 1.1.1
- Restore model deserialization validation.
- Derive `Clone` and `Serialize` for custom types.
- Derive `Serialize` for struct models.
- Publicize struct models.

### 1.1.0
- Add support for project roles.
- Update `allocation`, `project`, and `time` models for API updates.
- Add new `time` custom type to support `hh:mm`.

### 1.0.0
- First official release.

### 0.4.1
- Second release candidate.

### 0.4.0
- Release candidate.

### 0.3.1
- Fixes against second beta release.

### 0.3.0
- Second beta release.

### 0.2.0
- Initial beta release.

### 0.1.0
- Initial alpha release.