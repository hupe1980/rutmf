//! `WorkOrder`, its items, and the order state — TMF697 v4.

use serde::{Deserialize, Serialize};

use super::refs::{
    AppointmentRef, BillingAccountRef, EntityRef, PlaceRefOrValue, RelatedChannel, RelatedEntity,
    RelatedParty, Relationship,
};
use super::value::{Note, OrderPrice};
use super::work::Work;
use crate::core::macros::{tmf_patch_body, tmf_struct};
use crate::core::{ItemAction, Timestamp};

/// Where a work order or item stands — the v4 `WorkOrderStateType`, which
/// `WorkOrderItemStateType` repeats value for value.
///
/// ```text
/// acknowledged ─▶ pending ─▶ inProgress ─▶ completed | partial | failed
///      │             ▲  │        │
///      └▶ rejected   └ held ◀────┘
///
/// any open state ─▶ assessingCancellation ─▶ pendingCancellation ─▶ cancelled
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum WorkOrderState {
    /// Received and validated.
    #[serde(rename = "acknowledged")]
    Acknowledged,
    /// Refused at validation.
    #[serde(rename = "rejected")]
    Rejected,
    /// Accepted, not yet started.
    #[serde(rename = "pending")]
    Pending,
    /// Paused, waiting on something outside the work.
    #[serde(rename = "held")]
    Held,
    /// Being worked.
    #[serde(rename = "inProgress")]
    InProgress,
    /// Stopped at the requester's request.
    #[serde(rename = "cancelled")]
    Cancelled,
    /// Done.
    #[serde(rename = "completed")]
    Completed,
    /// Could not be done.
    #[serde(rename = "failed")]
    Failed,
    /// Done in part; nothing more will happen.
    #[serde(rename = "partial")]
    Partial,
    /// A cancellation was asked for and is being assessed.
    #[serde(rename = "assessingCancellation")]
    AssessingCancellation,
    /// A cancellation was accepted and is being carried out.
    #[serde(rename = "pendingCancellation")]
    PendingCancellation,
    /// A value outside the v4 enumeration, preserved verbatim.
    #[serde(untagged)]
    Other(String),
}

impl WorkOrderState {
    /// Whether the order or item has stopped moving: `completed`, `partial`,
    /// `failed`, `cancelled` or `rejected`.
    ///
    /// An unknown state is **not** final, so an adapter waiting for the field
    /// to finish keeps waiting rather than closing a job it does not
    /// understand. A pending cancellation is not final either: the work may
    /// still be on site.
    ///
    /// ```
    /// use rutmf::work_order::WorkOrderState;
    ///
    /// assert!(WorkOrderState::Completed.is_final());
    /// assert!(!WorkOrderState::PendingCancellation.is_final());
    /// assert!(!WorkOrderState::Other("closed".into()).is_final());
    /// ```
    #[must_use]
    pub fn is_final(&self) -> bool {
        matches!(
            self,
            Self::Rejected | Self::Cancelled | Self::Completed | Self::Failed | Self::Partial
        )
    }
}

tmf_struct! {
    @name = "WorkOrder";
    /// A request for field work, as the field-service system holds it.
    ///
    /// Parsed from responses and events, so nothing is required: a server that
    /// leaves out a member still yields a work order.
    pub struct WorkOrder {
        /// Server-assigned identifier.
        id: String,
        /// Canonical URI of this work order.
        href: String,
        /// When the order was cancelled.
        cancellation_date: Timestamp,
        /// Why the order was cancelled.
        cancellation_reason: String,
        /// Business category, e.g. `residential`.
        category: String,
        /// When the work was completed.
        completion_date: Timestamp,
        /// Free-text description.
        description: String,
        /// When the field-service system expects to finish.
        expected_completion_date: Timestamp,
        /// The requester's own identifier for the order.
        external_id: String,
        /// Who to notify about progress.
        notification_contact: String,
        /// When the order was placed.
        order_date: Timestamp,
        /// Priority from `0` (highest) to `4` (lowest), as a string.
        priority: String,
        /// When the requester wants the work done by.
        requested_completion_date: Timestamp,
        /// When the requester wants the work started.
        requested_start_date: Timestamp,
        /// When the work started.
        start_date: Timestamp,
        /// When `state` last changed.
        state_change_date: Timestamp,
        /// Version of the order.
        version: String,
        /// Agreements the work falls under.
        agreement: Vec<EntityRef>,
        /// The booked appointment.
        appointment: AppointmentRef,
        /// The account charged.
        billing_account: BillingAccountRef,
        /// Channels the order came through.
        channel: Vec<RelatedChannel>,
        /// A remark on the order. One, not a list, in v4.
        note: Note,
        /// Product or service orders this work belongs to.
        order: Vec<EntityRef>,
        /// Total prices of the order.
        order_total_price: Vec<OrderPrice>,
        /// Payments made for the work.
        payment: Vec<EntityRef>,
        /// Where the work happens.
        place: PlaceRefOrValue,
        /// Quotes the order follows from.
        quote: Vec<EntityRef>,
        /// Other related entities.
        related_entity: Vec<RelatedEntity>,
        /// Parties involved: requester, customer, technician.
        related_party: Vec<RelatedParty>,
        /// Where the order stands.
        state: WorkOrderState,
        /// The parts of the order.
        work_order_item: Vec<WorkOrderItem>,
        /// Links to other work orders.
        work_order_relationship: Vec<Relationship>,
    }
}

impl WorkOrder {
    /// A reference to this work order, if it has an `id` — what a
    /// [`CancelWorkOrderCreate`](super::CancelWorkOrderCreate) names.
    #[must_use]
    pub fn to_ref(&self) -> Option<EntityRef> {
        let id = self.id.as_deref()?;
        Some(
            EntityRef::builder()
                .id(id)
                .maybe_href(self.href.clone())
                .referred_type("WorkOrder")
                .build(),
        )
    }
}

tmf_struct! {
    @name = "WorkOrder";
    /// Body of a `POST /workOrder` — the v4 `WorkOrder_Create`.
    ///
    /// Items are **required**; the server owns `id`, `href`, `orderDate`,
    /// `state`, `completionDate` and `expectedCompletionDate`.
    ///
    /// ```
    /// use rutmf::core::ItemAction;
    /// use rutmf::work_order::{WorkOrderCreate, WorkOrderItem};
    ///
    /// let order = WorkOrderCreate::builder()
    ///     .work_order_item(vec![WorkOrderItem::new("1", ItemAction::Add)])
    ///     .build();
    /// assert_eq!(order.work_order_item.len(), 1);
    /// ```
    ///
    /// Leaving the items out does not compile:
    ///
    /// ```compile_fail
    /// let order = rutmf::work_order::WorkOrderCreate::builder().build();
    /// ```
    pub struct WorkOrderCreate {
        @required {
            /// The parts of the order.
            work_order_item: Vec<WorkOrderItem>,
        }
        /// When the order was cancelled.
        cancellation_date: Timestamp,
        /// Why the order was cancelled.
        cancellation_reason: String,
        /// Business category, e.g. `residential`.
        category: String,
        /// Free-text description.
        description: String,
        /// The requester's own identifier for the order.
        external_id: String,
        /// Who to notify about progress.
        notification_contact: String,
        /// Priority from `0` (highest) to `4` (lowest), as a string.
        priority: String,
        /// When the requester wants the work done by.
        requested_completion_date: Timestamp,
        /// When the requester wants the work started.
        requested_start_date: Timestamp,
        /// When the work started.
        start_date: Timestamp,
        /// When `state` last changed.
        state_change_date: Timestamp,
        /// Version of the order.
        version: String,
        /// Agreements the work falls under.
        agreement: Vec<EntityRef>,
        /// The booked appointment.
        appointment: AppointmentRef,
        /// The account charged.
        billing_account: BillingAccountRef,
        /// Channels the order came through.
        channel: Vec<RelatedChannel>,
        /// A remark on the order.
        note: Note,
        /// Product or service orders this work belongs to.
        order: Vec<EntityRef>,
        /// Total prices of the order.
        order_total_price: Vec<OrderPrice>,
        /// Payments made for the work.
        payment: Vec<EntityRef>,
        /// Where the work happens.
        place: PlaceRefOrValue,
        /// Quotes the order follows from.
        quote: Vec<EntityRef>,
        /// Other related entities.
        related_entity: Vec<RelatedEntity>,
        /// Parties involved: requester, customer, technician.
        related_party: Vec<RelatedParty>,
        /// Links to other work orders.
        work_order_relationship: Vec<Relationship>,
    }
}

tmf_struct! {
    @name = "WorkOrder";
    /// Body of a `PATCH /workOrder/{id}` — the v4 `WorkOrder_Update`.
    ///
    /// v4 marks `workOrderItem` required here too, so a patch carries the
    /// items it touches.
    pub struct WorkOrderUpdate {
        @required {
            /// The parts of the order.
            work_order_item: Vec<WorkOrderItem>,
        }
        /// When the order was cancelled.
        cancellation_date: Timestamp,
        /// Why the order was cancelled.
        cancellation_reason: String,
        /// Business category, e.g. `residential`.
        category: String,
        /// When the work was completed.
        completion_date: Timestamp,
        /// Free-text description.
        description: String,
        /// When the field-service system expects to finish.
        expected_completion_date: Timestamp,
        /// The requester's own identifier for the order.
        external_id: String,
        /// Who to notify about progress.
        notification_contact: String,
        /// Priority from `0` (highest) to `4` (lowest), as a string.
        priority: String,
        /// When the requester wants the work done by.
        requested_completion_date: Timestamp,
        /// When the requester wants the work started.
        requested_start_date: Timestamp,
        /// When the work started.
        start_date: Timestamp,
        /// When `state` last changed.
        state_change_date: Timestamp,
        /// Version of the order.
        version: String,
        /// Agreements the work falls under.
        agreement: Vec<EntityRef>,
        /// The booked appointment.
        appointment: AppointmentRef,
        /// The account charged.
        billing_account: BillingAccountRef,
        /// Channels the order came through.
        channel: Vec<RelatedChannel>,
        /// A remark on the order.
        note: Note,
        /// Product or service orders this work belongs to.
        order: Vec<EntityRef>,
        /// Total prices of the order.
        order_total_price: Vec<OrderPrice>,
        /// Payments made for the work.
        payment: Vec<EntityRef>,
        /// Where the work happens.
        place: PlaceRefOrValue,
        /// Quotes the order follows from.
        quote: Vec<EntityRef>,
        /// Other related entities.
        related_entity: Vec<RelatedEntity>,
        /// Parties involved: requester, customer, technician.
        related_party: Vec<RelatedParty>,
        /// Where the order stands.
        state: WorkOrderState,
        /// Links to other work orders.
        work_order_relationship: Vec<Relationship>,
    }
}

tmf_patch_body!(WorkOrderUpdate);

tmf_struct! {
    @name = "WorkOrderItem";
    /// One identified part of a work order: what to do, and the work it takes.
    ///
    /// Items nest: an item may carry sub-items in `work_order_item`.
    pub struct WorkOrderItem {
        /// Identifier of the item within the order, e.g. `1`.
        id: String,
        /// What to do.
        action: ItemAction,
        /// Narrative description.
        description: String,
        /// The booked appointment for this item.
        appointment: AppointmentRef,
        /// The account charged for this item.
        billing_account: BillingAccountRef,
        /// Prices of this item.
        item_price: Vec<OrderPrice>,
        /// Total prices of this item.
        item_total_price: Vec<OrderPrice>,
        /// A remark on the item.
        note: Note,
        /// Product or service order items this item fulfils.
        order_item: Vec<EntityRef>,
        /// Payments made for this item.
        payment: Vec<EntityRef>,
        /// Other related entities.
        related_entity: Vec<RelatedEntity>,
        /// Where the item stands.
        state: WorkOrderState,
        /// The unit of work, by reference or by value.
        work: Box<Work>,
        /// Sub-items.
        work_order_item: Vec<WorkOrderItem>,
        /// Links to other items.
        work_order_item_relationship: Vec<Relationship>,
    }
}

impl WorkOrderItem {
    /// Item `id` asking for `action`.
    pub fn new(id: impl Into<String>, action: ItemAction) -> Self {
        Self::builder().id(id).action(action).build()
    }
}
