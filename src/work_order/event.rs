//! The eight TMF697 v4 notifications.
//!
//! v4 events are a plain envelope — no `@type`, no `id` — whose `event` member
//! wraps the resource. Two envelopes cover all eight: [`WorkOrderEvent`] for
//! create, attribute change, delete, state change and information required on
//! a work order, [`CancelWorkOrderEvent`] for create, state change and
//! information required on a cancellation task. `eventType` says which.

use super::cancel::CancelWorkOrder;
use super::order::WorkOrder;
use crate::core::macros::tmf_value;
use crate::core::{EventKind, Timestamp};

tmf_value! {
    /// The `event` member of a [`WorkOrderEvent`].
    pub struct WorkOrderPayload {
        /// The work order the event is about.
        work_order: WorkOrder,
    }
}

tmf_value! {
    /// The `event` member of a [`CancelWorkOrderEvent`].
    pub struct CancelWorkOrderPayload {
        /// The cancellation task the event is about.
        cancel_work_order: CancelWorkOrder,
    }
}

tmf_value! {
    /// A notification about a work order.
    ///
    /// ```
    /// use rutmf::core::EventKind;
    /// use rutmf::work_order::{WorkOrderEvent, WorkOrderState};
    ///
    /// let json = r#"{"eventType":"WorkOrderStateChangeEvent",
    ///   "timeOcurred":"2026-12-07T09:30:00Z",
    ///   "event":{"workOrder":{"id":"WO-1","state":"inProgress"}}}"#;
    /// let event: WorkOrderEvent = serde_json::from_str(json).unwrap();
    ///
    /// assert_eq!(event.kind(), Some(EventKind::StateChange));
    /// assert_eq!(event.work_order().unwrap().state, Some(WorkOrderState::InProgress));
    /// ```
    pub struct WorkOrderEvent {
        /// Identifier of the notification.
        event_id: String,
        /// When the event happened.
        event_time: Timestamp,
        /// The event class, e.g. `WorkOrderStateChangeEvent`.
        event_type: String,
        /// Correlation identifier, for tracing a chain of events.
        correlation_id: String,
        /// The domain of the event.
        domain: String,
        /// Short title.
        title: String,
        /// Narrative description.
        description: String,
        /// Priority assigned by the emitter.
        priority: String,
        /// When the event occurred. TMF697 spells it `timeOcurred`.
        time_ocurred: Timestamp,
        /// The member that changed, on attribute-change and
        /// information-required events.
        field_path: String,
        /// The work order.
        event: WorkOrderPayload,
    }
}

impl WorkOrderEvent {
    /// What happened, read from `eventType`.
    #[must_use]
    pub fn kind(&self) -> Option<EventKind> {
        EventKind::from_event_name(self.event_type.as_deref()?)
    }

    /// The work order the event carries.
    #[must_use]
    pub fn work_order(&self) -> Option<&WorkOrder> {
        self.event.as_ref()?.work_order.as_ref()
    }
}

tmf_value! {
    /// A notification about a cancellation task.
    pub struct CancelWorkOrderEvent {
        /// Identifier of the notification.
        event_id: String,
        /// When the event happened.
        event_time: Timestamp,
        /// The event class, e.g. `CancelWorkOrderStateChangeEvent`.
        event_type: String,
        /// Correlation identifier, for tracing a chain of events.
        correlation_id: String,
        /// The domain of the event.
        domain: String,
        /// Short title.
        title: String,
        /// Narrative description.
        description: String,
        /// Priority assigned by the emitter.
        priority: String,
        /// When the event occurred. TMF697 spells it `timeOcurred`.
        time_ocurred: Timestamp,
        /// The member information is required for, on
        /// information-required events.
        field_path: String,
        /// The cancellation task.
        event: CancelWorkOrderPayload,
    }
}

impl CancelWorkOrderEvent {
    /// What happened, read from `eventType`.
    #[must_use]
    pub fn kind(&self) -> Option<EventKind> {
        EventKind::from_event_name(self.event_type.as_deref()?)
    }

    /// The cancellation task the event carries.
    #[must_use]
    pub fn cancel_work_order(&self) -> Option<&CancelWorkOrder> {
        self.event.as_ref()?.cancel_work_order.as_ref()
    }
}
