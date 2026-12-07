//! The unit of work an item carries, and who does it.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::refs::{
    AppointmentRef, BillingAccountRef, EntityRef, PartyRefOrValue, RelatedParty, RelatedPlace,
};
use super::value::{Characteristic, Note, Price, PriceAlteration, PriceType};
use crate::core::macros::tmf_struct;
use crate::core::{Quantity, TimePeriod, Timestamp};

/// Where a unit of work or a workforce assignment stands — the v4
/// `WorkStateType`, which `WorkforceEmployeeAssignmentStateType` repeats.
///
/// The order states without the two cancellation steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum WorkState {
    /// Received and validated.
    #[serde(rename = "acknowledged")]
    Acknowledged,
    /// Refused.
    #[serde(rename = "rejected")]
    Rejected,
    /// Accepted, not yet started.
    #[serde(rename = "pending")]
    Pending,
    /// Paused.
    #[serde(rename = "held")]
    Held,
    /// Being worked.
    #[serde(rename = "inProgress")]
    InProgress,
    /// Stopped.
    #[serde(rename = "cancelled")]
    Cancelled,
    /// Done.
    #[serde(rename = "completed")]
    Completed,
    /// Could not be done.
    #[serde(rename = "failed")]
    Failed,
    /// Done in part.
    #[serde(rename = "partial")]
    Partial,
    /// A value outside the v4 enumeration, preserved verbatim.
    #[serde(untagged)]
    Other(String),
}

impl WorkState {
    /// Whether the work has stopped moving. Unknown states are not final.
    #[must_use]
    pub fn is_final(&self) -> bool {
        matches!(
            self,
            Self::Rejected | Self::Cancelled | Self::Completed | Self::Failed | Self::Partial
        )
    }
}

tmf_struct! {
    @name = "Work";
    /// A unit of work, by reference (`id`, `@referredType`) or by value.
    ///
    /// The v4 `WorkRefOrValue`, and `Work` itself, which lacks only
    /// `@referredType`.
    pub struct Work {
        /// Identifier of the work.
        id: String,
        /// URI of the work.
        href: String,
        /// When the work was completed.
        completion_date: Timestamp,
        /// What the work is.
        description: String,
        /// When the work is expected to be completed.
        expected_completion_date: Timestamp,
        /// Name of the work.
        name: String,
        /// When the order that triggered the work was placed.
        order_date: Timestamp,
        /// How urgent the work is.
        work_priority: String,
        /// The kind of work, e.g. `installation`.
        work_type: String,
        /// How long the work took.
        actual_duration: Quantity,
        /// Agreements the work falls under.
        agreement: Vec<EntityRef>,
        /// The booked appointment.
        appointment: AppointmentRef,
        /// How long the work has taken so far.
        current_duration: Quantity,
        /// When the work is to be delivered.
        delivery_time_slot: TimePeriod,
        /// A remark on the work.
        note: Note,
        /// Where the work happens.
        place: Vec<RelatedPlace>,
        /// How long the work was planned to take.
        planned_duration: Quantity,
        /// How much work, e.g. `3 meters`.
        quantity: Quantity,
        /// Parties involved.
        related_party: Vec<RelatedParty>,
        /// How long the work is scheduled to take.
        scheduled_duration: Quantity,
        /// Where the work stands.
        state: WorkState,
        /// Sub-units of work.
        work: Vec<Work>,
        /// Characteristics of the work, e.g. the meter type.
        work_characteristic: Vec<Characteristic>,
        /// The work order items this work serves.
        work_order_item: Vec<RelatedWorkOrderItem>,
        /// Prices of the work.
        work_price: Vec<WorkPrice>,
        /// Links to other units of work.
        work_relationship: Vec<WorkRelationship>,
        /// The specification the work follows.
        work_specification: EntityRef,
        /// Who is assigned to the work.
        workforce_employee_assignment: Vec<WorkforceEmployeeAssignment>,
        @decimal {
            /// How far the work has got, in percent.
            percentage_complete: Decimal,
        }
        @renamed {
            /// The class of the work, when given by reference.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "WorkforceEmployeeAssignment";
    /// A worker assigned to a unit of work, with the skill and time it takes.
    pub struct WorkforceEmployeeAssignment {
        /// Identifier of the assignment.
        id: String,
        /// What the assignment is.
        description: String,
        /// The skill asked for, e.g. `electrician`.
        skill_type: String,
        /// Where the assignment stands.
        state: WorkState,
        /// When the worker is booked.
        time_slot: Vec<TimeSlot>,
        /// The worker.
        workforce_employee: PartyRefOrValue,
    }
}

tmf_struct! {
    @name = "TimeSlot";
    /// A period booked for a party.
    pub struct TimeSlot {
        /// Identifier of the slot.
        id: String,
        /// URI of the slot.
        href: String,
        /// The party the slot is booked for.
        related_party: RelatedParty,
        /// The period.
        valid_for: TimePeriod,
    }
}

tmf_struct! {
    @name = "WorkPrice";
    /// A price for a unit of work.
    pub struct WorkPrice {
        /// Narrative description.
        description: String,
        /// Name of the price.
        name: String,
        /// For recurring charges, the period.
        recurring_charge_period: String,
        /// Unit the price applies to.
        unit_of_measure: String,
        /// The account charged.
        billing_account: BillingAccountRef,
        /// The amount.
        price: Price,
        /// Discounts and surcharges applied.
        price_alteration: Vec<PriceAlteration>,
        /// Kind of price.
        price_type: PriceType,
        /// The catalog price this was derived from.
        product_offering_price: EntityRef,
    }
}

tmf_struct! {
    @name = "WorkRelationship";
    /// A typed link from one unit of work to another.
    pub struct WorkRelationship {
        /// Identifier of the relationship.
        id: String,
        /// URI of the relationship.
        href: String,
        /// The kind of relationship, e.g. `dependsOn`.
        relationship_type: String,
        /// The related work.
        work: Work,
        /// Characteristics of the relationship.
        work_relationship_characteristic: Vec<Characteristic>,
    }
}

tmf_struct! {
    @name = "RelatedWorkOrderItem";
    /// The work order item a unit of work serves.
    pub struct RelatedWorkOrderItem {
        /// The action of the item, e.g. `add`.
        order_item_action: String,
        /// Identifier of the item within its order.
        order_item_id: String,
        /// Role the item plays.
        role: String,
        /// URI of the work order.
        work_order_href: String,
        /// Identifier of the work order.
        work_order_id: String,
        @renamed {
            /// The class of the item.
            "@referredType" referred_type: String,
        }
    }
}
