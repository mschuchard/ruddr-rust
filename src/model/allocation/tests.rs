use super::*;

#[test]
fn test_allocation_deserialize() {
    let json_input = r#"
        {
          "id": "212b8272-ed2a-4a91-950a-8a06b3546144",
          "resourceTypeId": "placeholder",
          "assignmentTypeId": "project",
          "start": "2022-06-01",
          "end": "2022-08-31",
          "unit": "day",
          "hoursPerDay": 8,
          "hoursPerWeek": null,
          "hoursPerMonth": null,
          "hoursPerAllocation": null,
          "hoursRatioOfCapacity": null,
          "allocateOnTimeOffDays": false,
          "totalHours": 528,
          "isBillable": true,
          "bookingTypeId": "confirmed",
          "notes": null,
          "readOnly": false,
          "entity": "allocation",
          "createdAt": "2022-03-02T17:40:03.633Z",
          "member": {
            "id": "ec5543de-3b0f-47a0-b8ef-a6e18dc4b885",
            "name": "John Smith"
          },
          "placeholder": {
            "id": "e804cd57-8b98-437d-86f4-90e920a41774",
            "name": "Project Manager"
          },
          "project": {
            "id": "095e0780-48bf-472c-8deb-2fc3ebc7d90c",
            "name": "Vendor Portal",
            "client": {
              "id": "4cacdf11-71d1-4fbb-90ee-b091803581b0",
              "name": "Joe's Shop"
            }
          },
          "role": {
            "id": "7ad5a34a-07b7-48e9-a760-bd220d52e354",
            "name": "Project Manager"
          },
          "task": {
            "id": "9a7097a0-d71e-4ed2-9bc3-2dd7d797edc4",
            "name": "Project Status Reporting"
          },
          "timeOffType": {
            "id": "8fc28b3d-e179-4193-bbdd-09387be8a1e9",
            "name": "Holiday"
          }
        }"#;
    let allocation_deserialized = serde_json::from_str::<Allocation>(json_input)
        .expect("allocation could not be deserialized");
    let allocation = Allocation {
        id: types::UUID(String::from("212b8272-ed2a-4a91-950a-8a06b3546144")),
        resource_type_id: ResourceType::Placeholder,
        assignment_type_id: AssignmentType::Project,
        start: types::Date(String::from("2022-06-01")),
        end: types::Date(String::from("2022-08-31")),
        unit: Unit::Day,
        hours_per_day: Some(8.0),
        hours_per_week: None,
        hours_per_month: None,
        hours_per_allocation: None,
        hours_ratio_of_capacity: None,
        allocate_on_time_off_days: Some(false),
        total_hours: 528.0,
        is_billable: true,
        booking_type_id: BookingType::Confirmed,
        notes: None,
        read_only: false,
        entity: Entity::Allocation,
        created_at: types::Timestamp(String::from("2022-03-02T17:40:03.633Z")),
        member: Some(shared::Entity {
            id: types::UUID(String::from("ec5543de-3b0f-47a0-b8ef-a6e18dc4b885")),
            name: String::from("John Smith"),
        }),
        placeholder: Some(shared::Entity {
            id: types::UUID(String::from("e804cd57-8b98-437d-86f4-90e920a41774")),
            name: String::from("Project Manager"),
        }),
        project: Some(shared::Project {
            id: types::UUID(String::from("095e0780-48bf-472c-8deb-2fc3ebc7d90c")),
            name: String::from("Vendor Portal"),
            client: shared::Entity {
                id: types::UUID(String::from("4cacdf11-71d1-4fbb-90ee-b091803581b0")),
                name: String::from("Joe's Shop"),
            },
        }),
        role: Some(shared::Entity {
            id: types::UUID(String::from("7ad5a34a-07b7-48e9-a760-bd220d52e354")),
            name: String::from("Project Manager"),
        }),
        task: Some(shared::Entity {
            id: types::UUID(String::from("9a7097a0-d71e-4ed2-9bc3-2dd7d797edc4")),
            name: String::from("Project Status Reporting"),
        }),
        time_off_type: Some(shared::Entity {
            id: types::UUID(String::from("8fc28b3d-e179-4193-bbdd-09387be8a1e9")),
            name: String::from("Holiday"),
        }),
    };
    assert_eq!(
        allocation_deserialized, allocation,
        "allocation did not contain the expected values"
    );

    let json_inputs = &format!(
        r#"
        {{"results": [{json_input}],"hasMore": false}}
        "#
    );
    let allocations_deserialized = serde_json::from_str::<Allocations>(json_inputs)
        .expect("allocations could not be deserialized");
    let allocations = Allocations {
        results: vec![allocation],
        has_more: false,
    };
    assert_eq!(
        allocations_deserialized, allocations,
        "allocations did not contain the expected values"
    );
}

#[test]
fn test_assignment_type_display() {
    assert_eq!(AssignmentType::TimeOff.to_string(), "time_off")
}

#[test]
fn test_assignment_type_as_str() {
    for assignment_type in [AssignmentType::Project, AssignmentType::TimeOff] {
        // as_str must stay in sync with the serialized snake case value
        assert_eq!(
            serde_json::to_value(&assignment_type).unwrap(),
            serde_json::Value::String(String::from(assignment_type.as_str())),
        );
        assert_eq!(assignment_type.to_string(), assignment_type.as_str());
    }
}
