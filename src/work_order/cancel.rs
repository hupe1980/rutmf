//! Cancelling a work order — the `CancelWorkOrder` task.

use serde::{Deserialize, Serialize};

use super::refs::EntityRef;
use crate::core::Timestamp;
use crate::core::macros::tmf_struct;

/// Where a cancellation task stands — the v4 `TaskStateType`.
///
/// Not the v5 [`core::TaskState`](crate::core::TaskState): v4 has no
/// `acknowledged`, `rejected` or `cancelled`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum CancellationState {
    /// The request was accepted.
    #[serde(rename = "accepted")]
    Accepted,
    /// The cancellation failed.
    #[serde(rename = "terminatedWithError")]
    TerminatedWithError,
    /// The cancellation is being carried out.
    #[serde(rename = "inProgress")]
    InProgress,
    /// The work order is cancelled.
    #[serde(rename = "done")]
    Done,
    /// A value outside the v4 enumeration, preserved verbatim.
    #[serde(untagged)]
    Other(String),
}

impl CancellationState {
    /// Whether the task has finished: `done` or `terminatedWithError`.
    /// Unknown states are not finished.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        matches!(self, Self::Done | Self::TerminatedWithError)
    }
}

tmf_struct! {
    @name = "CancelWorkOrder";
    /// A request to cancel one work order, and how it went.
    pub struct CancelWorkOrder {
        /// Server-assigned identifier.
        id: String,
        /// Canonical URI of the task.
        href: String,
        /// Why the order is to be cancelled.
        cancellation_reason: String,
        /// When the cancellation took effect.
        effective_cancellation_date: Timestamp,
        /// When the requester wants it cancelled.
        requested_cancellation_date: Timestamp,
        /// Where the task stands.
        state: CancellationState,
        /// The work order to cancel.
        work_order: EntityRef,
    }
}

tmf_struct! {
    @name = "CancelWorkOrder";
    /// Body of a `POST /cancelWorkOrder` — the v4 `CancelWorkOrder_Create`.
    ///
    /// ```
    /// use rutmf::work_order::{CancelWorkOrderCreate, EntityRef};
    ///
    /// let cancel = CancelWorkOrderCreate::builder()
    ///     .work_order(EntityRef::new("WO-1"))
    ///     .cancellation_reason("customer moved")
    ///     .build();
    /// assert_eq!(cancel.work_order.id.as_deref(), Some("WO-1"));
    /// ```
    pub struct CancelWorkOrderCreate {
        @required {
            /// The work order to cancel.
            work_order: EntityRef,
        }
        /// Why the order is to be cancelled.
        cancellation_reason: String,
        /// When the requester wants it cancelled.
        requested_cancellation_date: Timestamp,
    }
}
