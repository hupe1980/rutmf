//! v4 notes, prices and characteristics.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::refs::{BillingAccountRef, EntityRef, Relationship};
use crate::core::Money;
use crate::core::Timestamp;
use crate::core::macros::tmf_struct;

tmf_struct! {
    @name = "Note";
    /// A remark on a work order or item: who wrote what, when.
    pub struct Note {
        /// Identifier of the note.
        id: String,
        /// Who wrote it.
        author: String,
        /// When it was written.
        date: Timestamp,
        /// The remark.
        text: String,
    }
}

impl Note {
    /// A note with this text.
    pub fn new(text: impl Into<String>) -> Self {
        Self::builder().text(text).build()
    }
}

tmf_struct! {
    @name = "Price";
    /// An amount before and after tax.
    ///
    /// `tax_rate` is a **percentage**: 19, not 0.19. Amounts are exact decimals.
    pub struct Price {
        /// Identifier of the price.
        id: String,
        /// URI of the price.
        href: String,
        /// The amount before tax.
        duty_free_amount: Money,
        /// The amount including tax.
        tax_included_amount: Money,
        @decimal {
            /// A percentage applied instead of an absolute amount.
            percentage: Decimal,
            /// Tax rate applied, as a percentage.
            tax_rate: Decimal,
        }
    }
}

tmf_struct! {
    @name = "PriceAlteration";
    /// A discount or surcharge applied to a price.
    pub struct PriceAlteration {
        /// Identifier of the alteration.
        id: String,
        /// URI of the alteration.
        href: String,
        /// How many charge periods it applies for.
        application_duration: i64,
        /// Narrative description.
        description: String,
        /// Name of the alteration.
        name: String,
        /// Kind of price altered, e.g. `recurring`.
        price_type: String,
        /// Order in which alterations apply; lowest first.
        priority: i64,
        /// For recurring charges, the period.
        recurring_charge_period: String,
        /// Unit the alteration applies to.
        unit_of_measure: String,
        /// The amount of the alteration.
        price: Price,
        /// The catalog price this was derived from.
        product_offering_price: EntityRef,
    }
}

tmf_struct! {
    @name = "OrderPrice";
    /// A price on a work order (`OrderPrice`) or item (`OrderItemPrice`).
    pub struct OrderPrice {
        /// Identifier of the price.
        id: String,
        /// URI of the price.
        href: String,
        /// Narrative description.
        description: String,
        /// Name of the price.
        name: String,
        /// Kind of price, e.g. `oneTime`.
        price_type: String,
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
        /// The catalog price this was derived from.
        product_offering_price: EntityRef,
    }
}

/// The kind of a [`WorkPrice`](super::WorkPrice) — the v4 `PriceType`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[non_exhaustive]
pub enum PriceType {
    /// Charged every period.
    #[serde(rename = "recurring")]
    Recurring,
    /// Charged once.
    #[serde(rename = "oneTime")]
    OneTime,
    /// Charged by use.
    #[serde(rename = "usage")]
    Usage,
    /// A value outside the v4 enumeration, preserved verbatim.
    #[serde(untagged)]
    Other(String),
}

tmf_struct! {
    @name = "Characteristic";
    /// A named value describing a unit of work or a party.
    ///
    /// The v4 form: one `value` of any JSON type, with `valueType` naming it.
    pub struct Characteristic {
        /// Identifier of the characteristic.
        id: String,
        /// Name of the characteristic, e.g. `meterType`.
        name: String,
        /// The JSON type of `value`, e.g. `string`.
        value_type: String,
        /// Links to other characteristics.
        characteristic_relationship: Vec<Relationship>,
        /// The value.
        value: Value,
    }
}

impl Characteristic {
    /// A characteristic `name` with `value`.
    pub fn new(name: impl Into<String>, value: impl Into<Value>) -> Self {
        Self::builder().name(name).value(value.into()).build()
    }
}
