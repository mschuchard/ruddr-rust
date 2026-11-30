use super::*;
use crate::client::client::Client;
use crate::interface::role;
use std::cell::RefCell;
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

// minimal page and item types so that the pagination loop is testable without http
struct FakeItem(types::UUID);

impl Identified for FakeItem {
    fn id(&self) -> &types::UUID {
        &self.0
    }
}

struct FakePage {
    results: Vec<FakeItem>,
    has_more: bool,
}

impl Page for FakePage {
    type Item = FakeItem;

    fn into_parts(self) -> (Vec<FakeItem>, bool) {
        (self.results, self.has_more)
    }
}

fn fake_item(id: &str) -> FakeItem {
    FakeItem(types::UUID::try_from(id).expect("uuid conversion failed"))
}

// role json with the id substituted so that distinct results can be served
fn role_json(id: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "name": "Project Manager",
        "isActive": true,
        "isBillable": true,
        "rate": 125,
        "createdAt": "2022-03-15T15:00:08.626Z",
        "project": {
            "id": "095e0780-48bf-472c-8deb-2fc3ebc7d90c",
            "name": "Vendor Portal",
            "client": {
                "id": "4cacdf11-71d1-4fbb-90ee-b091803581b0",
                "name": "Joe's Shop"
            }
        },
        "discipline": null,
        "practice": null,
        "location": null,
        "budget": {"billableHours": null, "nonBillableHours": null},
        "monthlyBudget": {"billableHours": null, "nonBillableHours": null}
    })
}

#[test]
fn test_limit_param() {
    assert_eq!(limit_param(None), "100");
    assert_eq!(limit_param(Some(25)), "25");
    assert_eq!(limit_param(Some(1)), "1");
    assert_eq!(limit_param(Some(100)), "100");
    // out of range values are clamped
    assert_eq!(limit_param(Some(0)), "1");
    assert_eq!(limit_param(Some(101)), "100");
    assert_eq!(limit_param(Some(u8::MAX)), "100");
}

#[tokio::test]
async fn test_all_follows_cursors() {
    let cursors = RefCell::new(Vec::new());
    let items = all(|cursor: Option<types::UUID>| {
        cursors.borrow_mut().push(cursor.clone());
        let page = match cursor.as_ref().map(<&str>::from) {
            None => FakePage {
                results: vec![
                    fake_item("00000000-0000-0000-0000-000000000001"),
                    fake_item("00000000-0000-0000-0000-000000000002"),
                ],
                has_more: true,
            },
            Some("00000000-0000-0000-0000-000000000002") => FakePage {
                results: vec![fake_item("00000000-0000-0000-0000-000000000003")],
                has_more: false,
            },
            Some(other) => panic!("unexpected cursor {other}"),
        };
        async move { Ok::<_, ClientError>(page) }
    })
    .await
    .expect("pagination failed");

    assert_eq!(items.len(), 3, "pagination did not concatenate all pages");
    // first page has no cursor, and the second page cursor is the last id of the first page
    assert_eq!(
        *cursors.borrow(),
        vec![
            None,
            Some(types::UUID::try_from("00000000-0000-0000-0000-000000000002").unwrap())
        ]
    );
}

#[tokio::test]
async fn test_all_stops_on_empty_page_with_has_more() {
    let calls = RefCell::new(0);
    let items = all(|_cursor: Option<types::UUID>| {
        *calls.borrow_mut() += 1;
        async {
            Ok::<_, ClientError>(FakePage {
                results: Vec::new(),
                has_more: true,
            })
        }
    })
    .await
    .expect("pagination failed");

    assert!(items.is_empty());
    assert_eq!(*calls.borrow(), 1, "pagination looped on an empty page");
}

#[tokio::test]
async fn test_all_propagates_error() {
    let result =
        all(|_cursor: Option<types::UUID>| async { Err::<FakePage, _>(ClientError::MissingToken) })
            .await;
    assert!(matches!(result, Err(ClientError::MissingToken)));
}

#[tokio::test]
async fn test_all_roles() {
    let first_id = "7ad5a34a-07b7-48e9-a760-bd220d52e354";
    let second_id = "9a7097a0-d71e-4ed2-9bc3-2dd7d797edc4";
    let server = MockServer::start().await;
    // first page has no cursor
    Mock::given(method("GET"))
        .and(path("/api/workspace/project-roles"))
        .and(query_param("limit", "1"))
        .and(query_param_is_missing("startingAfter"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "results": [role_json(first_id)],
            "hasMore": true,
        })))
        .expect(1)
        .mount(&server)
        .await;
    // second page is requested with the id of the last result of the first page
    Mock::given(method("GET"))
        .and(path("/api/workspace/project-roles"))
        .and(query_param("startingAfter", first_id))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "results": [role_json(second_id)],
            "hasMore": false,
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::with_base_url(
        Some("abcdefghi123456789"),
        None,
        &format!("{}/api/workspace/", server.uri()),
    )
    .expect("client with token could not be constructed");

    let roles = all(|cursor| role::roles(&client, None, cursor, None, Some(1)))
        .await
        .expect("pagination of roles failed");
    assert_eq!(
        roles
            .iter()
            .map(|role| String::from(role.id.clone()))
            .collect::<Vec<_>>(),
        vec![first_id, second_id],
    );
}
