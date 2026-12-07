//! Work orders: field work requested and tracked — TMF697 **v4.0.0**.
//!
//! TM Forum publishes TMF697 Work Order Management only as v4, so this module
//! models v4 while the rest of the crate models v5. Its types are its own: a v4
//! [`RelatedParty`] is flat (`id`, `role`, `@referredType`), a v4 reference is
//! an [`EntityRef`], and neither stands in for the v5 type of the same name.
//! Money, quantities and time periods are the same on the wire in both
//! versions and are shared with [`core`](crate::core).
//!
//! # Placing a work order
//!
//! ```
//! use rutmf::core::ItemAction;
//! use rutmf::work_order::{
//!     PlaceRefOrValue, RelatedParty, WorkOrder, WorkOrderCreate, WorkOrderItem, WorkOrderState,
//! };
//!
//! let order = WorkOrderCreate::builder()
//!     .external_id("nameplate-4711")
//!     .place(PlaceRefOrValue::builder().id("ADDR-9").referred_type("GeographicAddress").build())
//!     .related_party(vec![RelatedParty::new("requester", "Organization", "nameplate")])
//!     .work_order_item(vec![
//!         WorkOrderItem::builder().id("1").action(ItemAction::Add).description("install meter").build(),
//!         WorkOrderItem::new("2", ItemAction::Delete),
//!     ])
//!     .build();
//! let body = serde_json::to_string(&order).unwrap();
//!
//! // The field-service system answers with the order and its state.
//! let reply = r#"{"id":"WO-1","state":"inProgress","workOrderItem":[{"id":"1","action":"add"}]}"#;
//! let placed: WorkOrder = serde_json::from_str(reply).unwrap();
//! assert_eq!(placed.state, Some(WorkOrderState::InProgress));
//! # assert!(body.contains(r#""action":"delete""#));
//! ```
//!
//! # States
//!
//! [`WorkOrderState`] serves the order and each item. Eleven values:
//! `acknowledged`, `rejected`, `pending`, `held`, `inProgress`, `cancelled`,
//! `completed`, `failed`, `partial`, `assessingCancellation`,
//! `pendingCancellation`. Anything else is kept as `Other`, and
//! [`is_final`](WorkOrderState::is_final) answers no for it.
//!
//! # Events
//!
//! [`WorkOrderEvent`] and [`CancelWorkOrderEvent`] carry the eight
//! notifications; [`kind`](WorkOrderEvent::kind) says which. v4 spells the
//! occurrence time `timeOcurred`, and so does this module.
//!
//! # Not here
//!
//! Types only: no client or server. The worker's full party record on an assignment is kept as
//! received; see [`PartyRefOrValue`].

mod cancel;
mod event;
mod order;
mod refs;
mod value;
mod work;

pub use cancel::{CancelWorkOrder, CancelWorkOrderCreate, CancellationState};
pub use event::{CancelWorkOrderEvent, CancelWorkOrderPayload, WorkOrderEvent, WorkOrderPayload};
pub use order::{WorkOrder, WorkOrderCreate, WorkOrderItem, WorkOrderState, WorkOrderUpdate};
pub use refs::{
    AppointmentRef, BillingAccountRef, EntityRef, PartyRefOrValue, PlaceRefOrValue, RelatedChannel,
    RelatedEntity, RelatedParty, RelatedPlace, Relationship,
};
pub use value::{Characteristic, Note, OrderPrice, Price, PriceAlteration, PriceType};
pub use work::{
    RelatedWorkOrderItem, TimeSlot, Work, WorkPrice, WorkRelationship, WorkState,
    WorkforceEmployeeAssignment,
};
