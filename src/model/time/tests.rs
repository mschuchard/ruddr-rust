use super::*;

#[test]
fn test_time_deserialize() {
    let json_input = r#"
        {
          "id": "4497fa99-27a4-4509-9748-83e4399296e3",
          "typeId": "project_time",
          "statusId": "approved",
          "clientStatusId": "not_created",
          "date": "2022-03-08",
          "minutes": 120,
          "timerStartedAt": "2022-03-10T17:50:48.808Z",
          "notes": null,
          "isBillable": true,
          "invoiced": true,
          "rateCurrency": "USD",
          "rate": 100,
          "costCurrency": "USD",
          "costPerHour": 50,
          "createdAt": "2022-03-11T16:13:40.715Z",
          "startTime": "01:00",
          "endTime": "03:00",
          "member": {
            "id": "ec5543de-3b0f-47a0-b8ef-a6e18dc4b885",
            "name": "John Smith"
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
          },
          "timesheet": {
            "id": "8c3f7a92-e14b-4d60-b5a1-2f09d7c63e18",
            "submittedOn": "2025-01-19T17:32:10.541Z"
          },
          "invoice": {
            "id": "86a4f846-3e3b-43a2-bd9b-f5afabdad447",
            "number": "INV-0001",
            "line": null
          }
        }"#;
    let time_entry_deserialized = serde_json::from_str::<TimeEntry>(json_input)
        .expect("time entry could not be deserialized");
    let time_entry = TimeEntry {
        id: types::UUID(String::from("4497fa99-27a4-4509-9748-83e4399296e3")),
        type_id: Type::ProjectTime,
        status_id: shared::Status::Approved,
        client_status_id: Some(ClientStatus::NotCreated),
        date: types::Date(String::from("2022-03-08")),
        minutes: 120,
        timer_started_at: Some(types::Timestamp(String::from("2022-03-10T17:50:48.808Z"))),
        notes: None,
        is_billable: true,
        invoiced: true,
        rate_currency: Some(String::from("USD")),
        rate: Some(100.0),
        cost_currency: Some(String::from("USD")),
        cost_per_hour: Some(50.0),
        created_at: types::Timestamp(String::from("2022-03-11T16:13:40.715Z")),
        start_time: Some(types::Time(String::from("01:00"))),
        end_time: Some(types::Time(String::from("03:00"))),
        member: shared::Entity {
            id: types::UUID(String::from("ec5543de-3b0f-47a0-b8ef-a6e18dc4b885")),
            name: String::from("John Smith"),
        },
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
        timesheet: Some(Timesheet {
            id: types::UUID(String::from("8c3f7a92-e14b-4d60-b5a1-2f09d7c63e18")),
            submitted_on: types::Timestamp(String::from("2025-01-19T17:32:10.541Z")),
        }),
        invoice: Some(Invoice {
            id: types::UUID(String::from("86a4f846-3e3b-43a2-bd9b-f5afabdad447")),
            number: String::from("INV-0001"),
            line: None,
        }),
    };
    assert_eq!(
        time_entry_deserialized, time_entry,
        "time entry did not contain the expected values"
    );

    let json_inputs = &format!(
        r#"
        {{"results": [{json_input}],"hasMore": false}}
        "#
    );
    let time_entries_deserialized = serde_json::from_str::<TimeEntries>(json_inputs)
        .expect("time_entries could not be deserialized");
    let time_entries = TimeEntries {
        results: vec![time_entry],
        has_more: false,
    };
    assert_eq!(
        time_entries_deserialized, time_entries,
        "time_entries did not contain the expected values"
    );
}

#[test]
fn test_type_as_str() {
    for time_type in [Type::ProjectTime, Type::TimeOff] {
        // as_str must stay in sync with the serialized snake case value
        assert_eq!(
            serde_json::to_value(&time_type).unwrap(),
            serde_json::Value::String(String::from(time_type.as_str())),
        );
        assert_eq!(time_type.to_string(), time_type.as_str());
    }
}
