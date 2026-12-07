//! The v4 references a work order carries.
//!
//! v4 references are flat: `{id, href, name, @referredType}`, with any role
//! alongside. They are not the v5 [`Ref`](crate::core::Ref), and a v4
//! [`RelatedParty`] is not the v5 [`core::RelatedParty`](crate::core::RelatedParty)
//! and its `partyOrPartyRole` wrapper.

use serde_json::Value;

use super::value::Characteristic;
use crate::core::macros::tmf_struct;

tmf_struct! {
    @name = "EntityRef";
    /// A reference to another entity, by `id`.
    ///
    /// TMF697 declares eleven reference schemas with exactly these members —
    /// `AgreementRef`, `OrderRef`, `OrderItemRef`, `PaymentRef`, `PlaceRef`,
    /// `ProductOfferingPriceRef`, `QuoteRef`, `WorkOrderRef`, `WorkRef`,
    /// `WorkSpecificationRef` and `EntityRef` itself — so they are one type
    /// here. The field it sits in says what it refers to.
    ///
    /// ```
    /// use rutmf::work_order::EntityRef;
    ///
    /// let quote = EntityRef::new("Q-7");
    /// assert_eq!(serde_json::to_string(&quote).unwrap(), r#"{"id":"Q-7","@type":"EntityRef"}"#);
    /// ```
    pub struct EntityRef {
        /// Identifier of the referred entity.
        id: String,
        /// URI of the referred entity.
        href: String,
        /// Name of the referred entity.
        name: String,
        @renamed {
            /// The actual class of the referred entity.
            "@referredType" referred_type: String,
        }
    }
}

impl EntityRef {
    /// A reference to the entity with this `id`.
    pub fn new(id: impl Into<String>) -> Self {
        Self::builder().id(id).build()
    }
}

tmf_struct! {
    @name = "AppointmentRef";
    /// A reference to an appointment — when the field visit is booked.
    pub struct AppointmentRef {
        /// Identifier of the appointment.
        id: String,
        /// URI of the appointment.
        href: String,
        /// What the appointment is for.
        description: String,
        @renamed {
            /// The actual class of the appointment.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "BillingAccountRef";
    /// A reference to the billing account charged for the work.
    pub struct BillingAccountRef {
        /// Identifier of the account.
        id: String,
        /// URI of the account.
        href: String,
        /// Name of the account.
        name: String,
        /// How the account is rated, e.g. `prepaid`, `postpaid`.
        rating_type: String,
        @renamed {
            /// The actual class of the account.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "RelatedParty";
    /// A party in a named role: the v4 flat form.
    ///
    /// `id` and `@referredType` say who; `role` says why — `requester`,
    /// `technician`, `customer`. Not the v5 [`core::RelatedParty`], which
    /// wraps the party in `partyOrPartyRole`:
    ///
    /// ```compile_fail
    /// use rutmf::work_order::WorkOrder;
    ///
    /// let v5 = rutmf::core::RelatedParty::new("customer", rutmf::core::Ref::<rutmf::core::Party>::new("42"));
    /// WorkOrder::builder().related_party(vec![v5]).build();
    /// ```
    ///
    /// [`core::RelatedParty`]: crate::core::RelatedParty
    pub struct RelatedParty {
        /// Identifier of the party.
        id: String,
        /// URI of the party.
        href: String,
        /// Name of the party.
        name: String,
        /// Role the party plays.
        role: String,
        @renamed {
            /// The class of the party, e.g. `Individual`, `Organization`.
            "@referredType" referred_type: String,
        }
    }
}

impl RelatedParty {
    /// The party `id`, of class `referred_type`, in `role`.
    ///
    /// ```
    /// use rutmf::work_order::RelatedParty;
    ///
    /// let requester = RelatedParty::new("requester", "Organization", "nameplate");
    /// assert_eq!(
    ///     serde_json::to_value(&requester).unwrap(),
    ///     serde_json::json!({"id": "nameplate", "role": "requester",
    ///         "@referredType": "Organization", "@type": "RelatedParty"}),
    /// );
    /// ```
    pub fn new(
        role: impl Into<String>,
        referred_type: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        Self::builder()
            .role(role)
            .referred_type(referred_type)
            .id(id)
            .build()
    }
}

tmf_struct! {
    @name = "RelatedEntity";
    /// Any other entity related to the work order, in a named role.
    pub struct RelatedEntity {
        /// Identifier of the entity.
        id: String,
        /// URI of the entity.
        href: String,
        /// Name of the entity.
        name: String,
        /// Role the entity plays.
        role: String,
        @renamed {
            /// The class of the entity.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "RelatedChannel";
    /// A sales or service channel related to the work order.
    pub struct RelatedChannel {
        /// Identifier of the channel.
        id: String,
        /// URI of the channel.
        href: String,
        /// Name of the channel.
        name: String,
        /// Role the channel plays.
        role: String,
        @renamed {
            /// The class of the channel.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "RelatedPlaceRefOrValue";
    /// A place in a named role — where a unit of work happens.
    ///
    /// The v4 `RelatedPlaceRefOrValue`: flat, unlike the v5
    /// [`core::RelatedPlace`](crate::core::RelatedPlace).
    pub struct RelatedPlace {
        /// Identifier of the place.
        id: String,
        /// URI of the place.
        href: String,
        /// Name of the place.
        name: String,
        /// Role the place plays, e.g. `installationAddress`.
        role: String,
        @renamed {
            /// The class of the place, e.g. `GeographicAddress`.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "PlaceRefOrValue", @ref = "PlaceRef";
    /// The place a work order is for, by reference or by value.
    ///
    /// A value — a geographic address, say — keeps its own members in
    /// `extensions`.
    pub struct PlaceRefOrValue {
        /// Identifier of the place.
        id: String,
        /// URI of the place.
        href: String,
        /// Name of the place.
        name: String,
        @renamed {
            /// The class of the place, e.g. `GeographicAddress`.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "PartyRefOrValue";
    /// The worker on an assignment, by reference or by value.
    ///
    /// A dispatcher identifies the worker by `id`. The rest of the v4 party
    /// record — contact media, credit ratings, external references, tax
    /// exemptions — belongs to Party Management and is kept as received.
    pub struct PartyRefOrValue {
        /// Identifier of the party.
        id: String,
        /// URI of the party.
        href: String,
        /// Name of the party.
        name: String,
        /// How to reach the party, as received.
        contact_medium: Vec<Value>,
        /// Credit ratings, as received.
        credit_rating: Vec<Value>,
        /// Identifiers in other systems, as received.
        external_reference: Vec<Value>,
        /// Characteristics of the party.
        party_characteristic: Vec<Characteristic>,
        /// Parties related to this one.
        related_party: Vec<RelatedParty>,
        /// Tax exemptions, as received.
        tax_exemption_certificate: Vec<Value>,
        @renamed {
            /// The class of the party, e.g. `Individual`.
            "@referredType" referred_type: String,
        }
    }
}

tmf_struct! {
    @name = "OrderRelationship";
    /// A typed link to another order, item or characteristic.
    ///
    /// TMF697 declares `OrderRelationship`, `OrderItemRelationship` and
    /// `CharacteristicRelationship` with these members.
    pub struct Relationship {
        /// Identifier of the related entity.
        id: String,
        /// URI of the related entity.
        href: String,
        /// The kind of relationship, e.g. `dependsOn`.
        relationship_type: String,
    }
}
