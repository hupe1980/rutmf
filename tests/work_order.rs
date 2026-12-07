//! TMF697 v4 work orders on the wire.
//!
//! The v4 document ships no examples, so the payloads here are written to use
//! every member of a work order, its items and its work; `coverage.rs` checks
//! that the members are the specified ones.

#![cfg(feature = "work-order")]
#![recursion_limit = "256"]

use rust_decimal::Decimal;
use rutmf::core::{EventKind, ItemAction};
use rutmf::work_order::{
    CancelWorkOrder, CancelWorkOrderCreate, CancelWorkOrderEvent, CancellationState, EntityRef,
    WorkOrder, WorkOrderCreate, WorkOrderEvent, WorkOrderItem, WorkOrderState, WorkState,
};
use serde_json::{Value, json};

fn round_trip<T: serde::de::DeserializeOwned + serde::Serialize>(payload: &Value) -> Value {
    let typed: T = serde_json::from_value(payload.clone()).expect("payload parses");
    serde_json::to_value(&typed).expect("payload serialises")
}

#[allow(
    clippy::unreadable_literal,
    reason = "an amount, written as it appears on the wire"
)]
fn full_work_order() -> Value {
    json!({
        "id": "WO-1", "href": "https://fsm.example/workOrder/WO-1",
        "cancellationDate": "2026-12-09T08:00:00Z", "cancellationReason": "n/a",
        "category": "residential", "completionDate": "2026-12-08T16:00:00Z",
        "description": "meter exchange", "expectedCompletionDate": "2026-12-08T17:00:00Z",
        "externalId": "nameplate-4711", "notificationContact": "ops@example.org",
        "orderDate": "2026-12-07T09:00:00Z", "priority": "1",
        "requestedCompletionDate": "2026-12-10T00:00:00Z",
        "requestedStartDate": "2026-12-08T08:00:00Z", "startDate": "2026-12-08T08:15:00Z",
        "stateChangeDate": "2026-12-08T08:15:00Z", "version": "2",
        "agreement": [{"id": "AG-1", "@referredType": "Agreement"}],
        "appointment": {"id": "AP-1", "description": "morning slot"},
        "billingAccount": {"id": "BA-1", "ratingType": "postpaid"},
        "channel": [{"id": "CH-1", "role": "portal"}],
        "note": {"author": "dispatcher", "date": "2026-12-07T09:01:00Z", "text": "dog on site"},
        "order": [{"id": "PO-1", "@referredType": "ProductOrder"}],
        "orderTotalPrice": [{"priceType": "oneTime", "price": {
            "dutyFreeAmount": {"unit": "EUR", "value": -14.81481468}, "taxRate": 19}}],
        "payment": [{"id": "PAY-1"}],
        "place": {"id": "ADDR-9", "@referredType": "GeographicAddress",
                  "streetName": "Hauptstraße", "streetNr": "1"},
        "quote": [{"id": "Q-1"}],
        "relatedEntity": [{"id": "M-77", "role": "meter", "@referredType": "Resource"}],
        "relatedParty": [{"id": "nameplate", "role": "requester", "@referredType": "Organization"}],
        "state": "inProgress",
        "workOrderRelationship": [{"id": "WO-0", "relationshipType": "dependsOn"}],
        "workOrderItem": [{
            "id": "1", "action": "add", "description": "install meter", "state": "inProgress",
            "itemPrice": [{"priceType": "oneTime", "price": {"taxIncludedAmount": {"unit": "EUR", "value": 120.5}}}],
            "orderItem": [{"id": "PO-1-1"}],
            "workOrderItemRelationship": [{"id": "2", "relationshipType": "dependsOn"}],
            "work": {
                "name": "meter installation", "workType": "installation", "percentageComplete": 40,
                "state": "inProgress",
                "place": [{"id": "ADDR-9", "role": "installationAddress"}],
                "plannedDuration": {"amount": 2.5, "units": "hours"},
                "deliveryTimeSlot": {"startDateTime": "2026-12-08T08:00:00Z"},
                "workCharacteristic": [{"name": "meterType", "value": "smart", "valueType": "string"}],
                "workOrderItem": [{"workOrderId": "WO-1", "orderItemId": "1"}],
                "workPrice": [{"priceType": "oneTime", "price": {"taxRate": 7}}],
                "workSpecification": {"id": "WS-install"},
                "workforceEmployeeAssignment": [{
                    "id": "A-1", "description": "fit meter", "skillType": "electrician",
                    "state": "acknowledged",
                    "timeSlot": [{"validFor": {"startDateTime": "2026-12-08T08:00:00Z",
                                               "endDateTime": "2026-12-08T10:00:00Z"}}],
                    "workforceEmployee": {"id": "E-5", "name": "Ada",
                        "contactMedium": [{"mediumType": "phone", "characteristic": {"phoneNumber": "+49 1"}}]}
                }]
            },
            "workOrderItem": [{"id": "1.1", "action": "noChange"}]
        }],
        "@type": "WorkOrder",
        "@baseType": "WorkOrder",
        "@schemaLocation": "https://fsm.example/schema/WorkOrder.json"
    })
}

/// tmf697-work-order/SR-001
#[test]
fn a_work_order_with_unknown_members_round_trips_unchanged() {
    let mut payload = full_work_order();
    payload["x-vendor"] = json!({"crew": 3});
    payload["state"] = json!("awaitingParts");
    // A v5-shaped party by mistake: kept, not dropped.
    payload["relatedParty"]
        .as_array_mut()
        .unwrap()
        .push(json!({"role": "customer", "partyOrPartyRole": {"id": "42", "@type": "PartyRef"}}));

    assert_eq!(round_trip::<WorkOrder>(&payload), payload);

    let order: WorkOrder = serde_json::from_value(payload).unwrap();
    assert_eq!(
        order.state,
        Some(WorkOrderState::Other("awaitingParts".into()))
    );
    let item = &order.work_order_item.as_ref().unwrap()[0];
    assert_eq!(item.action, Some(ItemAction::Add));
    let work = item.work.as_ref().unwrap();
    assert_eq!(work.state, Some(WorkState::InProgress));
    assert_eq!(work.percentage_complete, Some(Decimal::from(40)));
}

/// tmf697-work-order/SR-002
#[test]
fn only_terminal_states_are_final_and_every_state_keeps_its_spelling() {
    let states = [
        ("acknowledged", false),
        ("rejected", true),
        ("pending", false),
        ("held", false),
        ("inProgress", false),
        ("cancelled", true),
        ("completed", true),
        ("failed", true),
        ("partial", true),
        ("assessingCancellation", false),
        ("pendingCancellation", false),
        ("closed", false), // not a v4 state
    ];
    for (wire, terminal) in states {
        let state: WorkOrderState = serde_json::from_value(json!(wire)).unwrap();
        assert_eq!(state.is_final(), terminal, "{wire}");
        assert_eq!(serde_json::to_value(&state).unwrap(), json!(wire));
    }
    assert!(matches!(
        serde_json::from_value::<WorkOrderState>(json!("closed")).unwrap(),
        WorkOrderState::Other(_)
    ));
    assert!(!CancellationState::InProgress.is_finished());
    assert!(CancellationState::TerminatedWithError.is_finished());
}

/// tmf697-work-order/SR-003
#[test]
fn prices_keep_every_digit() {
    let payload = full_work_order();
    let back = round_trip::<WorkOrder>(&payload);
    assert_eq!(
        serde_json::to_string(&back["orderTotalPrice"]).unwrap(),
        r#"[{"priceType":"oneTime","price":{"dutyFreeAmount":{"unit":"EUR","value":-14.81481468},"taxRate":19}}]"#
    );
}

/// tmf697-work-order/SR-004
///
/// `serde_json` stops at depth 128, so a hostile payload is an error. Every
/// nested path a work order has reaches that limit on a 2 MiB thread — Rust's
/// default — in an optimised build; unoptimised frames are several times
/// larger, so a debug build is given 8 MiB.
#[test]
fn nesting_too_deep_is_an_error_not_a_crash() {
    const STACK: usize = if cfg!(debug_assertions) {
        8 << 20
    } else {
        2 << 20
    };
    let nest = |open: &str, close: &str, head: &str, tail: &str| {
        format!(
            "{head}{}{}{tail}",
            open.repeat(10_000),
            close.repeat(10_000)
        )
    };
    let payloads = [
        nest(
            r#"{"id":"x","workOrderItem":["#,
            "]}",
            r#"{"workOrderItem":["#,
            "]}",
        ),
        nest(
            r#"{"work":["#,
            "]}",
            r#"{"workOrderItem":[{"id":"1","work":"#,
            "}]}",
        ),
        nest(
            r#"{"workRelationship":[{"work":"#,
            "}]}",
            r#"{"workOrderItem":[{"id":"1","work":"#,
            "}]}",
        ),
    ];
    for payload in payloads {
        let error = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn(move || {
                serde_json::from_str::<WorkOrder>(&payload)
                    .unwrap_err()
                    .to_string()
            })
            .unwrap()
            .join()
            .expect("parsing overflowed the stack");
        assert!(error.contains("recursion limit"), "{error}");
    }
}

#[test]
fn a_create_body_without_type_parses_and_one_built_carries_it() {
    let body: WorkOrderCreate =
        serde_json::from_value(json!({"workOrderItem": [{"id": "1", "action": "add"}]})).unwrap();
    assert_eq!(body.type_name(), "WorkOrder");
    assert_eq!(
        serde_json::to_value(&body).unwrap(),
        json!({"workOrderItem": [{"id": "1", "action": "add"}]}),
        "nothing absent on the way in is added on the way out"
    );

    let built = WorkOrderCreate::builder()
        .work_order_item(vec![WorkOrderItem::new("1", ItemAction::Add)])
        .build();
    assert_eq!(serde_json::to_value(&built).unwrap()["@type"], "WorkOrder");
}

#[test]
fn a_state_change_event_round_trips_and_names_its_kind() {
    let payload = json!({
        "eventId": "EV-1", "eventTime": "2026-12-08T08:15:01Z",
        "eventType": "WorkOrderStateChangeEvent", "correlationId": "c-1",
        "domain": "fieldService", "title": "state", "description": "started",
        "priority": "3", "timeOcurred": "2026-12-08T08:15:00Z",
        "event": {"workOrder": full_work_order()}
    });
    assert_eq!(round_trip::<WorkOrderEvent>(&payload), payload);

    let event: WorkOrderEvent = serde_json::from_value(payload).unwrap();
    assert_eq!(event.kind(), Some(EventKind::StateChange));
    assert_eq!(
        event.work_order().unwrap().state,
        Some(WorkOrderState::InProgress)
    );

    let changed: WorkOrderEvent = serde_json::from_value(json!({
        "eventType": "WorkOrderAttributeValueChangeEvent", "fieldPath": "requestedStartDate"
    }))
    .unwrap();
    assert_eq!(changed.kind(), Some(EventKind::AttributeValueChange));
}

#[test]
fn a_cancellation_names_its_work_order() {
    let order: WorkOrder = serde_json::from_value(full_work_order()).unwrap();
    let cancel = CancelWorkOrderCreate::builder()
        .work_order(order.to_ref().unwrap())
        .cancellation_reason("customer moved")
        .build();
    assert_eq!(
        serde_json::to_value(&cancel).unwrap(),
        json!({
            "cancellationReason": "customer moved",
            "workOrder": {"id": "WO-1", "href": "https://fsm.example/workOrder/WO-1",
                          "@referredType": "WorkOrder", "@type": "EntityRef"},
            "@type": "CancelWorkOrder"
        })
    );

    let payload = json!({
        "eventType": "CancelWorkOrderStateChangeEvent", "timeOcurred": "2026-12-09T08:00:00Z",
        "event": {"cancelWorkOrder": {"id": "C-1", "state": "done", "workOrder": {"id": "WO-1"}}}
    });
    assert_eq!(round_trip::<CancelWorkOrderEvent>(&payload), payload);
    let event: CancelWorkOrderEvent = serde_json::from_value(payload).unwrap();
    let task: &CancelWorkOrder = event.cancel_work_order().unwrap();
    assert_eq!(task.state, Some(CancellationState::Done));
    assert_eq!(
        task.work_order,
        Some(EntityRef::builder().id("WO-1").at_type("").build())
    );
}
