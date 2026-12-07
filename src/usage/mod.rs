//! Usage: what a customer consumed, and what it was rated at — TMF635.
//!
//! A [`ProductUsage`] is one usage record against a product: a call, a data
//! session, an event. Mediation creates it, rating prices it, and billing puts
//! it on a bill. Its [`ProductUsageStatus`] says how far it has got:
//!
//! ```text
//! initialized ──▶ validated ──▶ rated ──▶ (corrected record) …
//!      │              │           └──────▶ superseded
//!      └─▶ rejected   └─▶ notRated / failed
//! ```
//!
//! # Prices live on the record
//!
//! TMF635 v4 had a separate `RatedProductUsage`. **v5 has none**: a rated record
//! carries its prices in `usage_product_price`, the same
//! [`ProductPrice`](crate::product::ProductPrice) TMF622 and TMF637 use, with
//! money as an exact decimal.
//!
//! # Rating a credit
//!
//! A credit is a negative amount, kept exact: rate at full precision and round
//! on the bill, not on the usage record. `Price.taxRate` is a **percentage**, so
//! a fractional VAT rate of `0.19` goes out as `19`.
//!
//! ```
//! use rust_decimal::Decimal;
//! use rutmf::core::{Money, Price};
//! use rutmf::product::ProductPrice;
//! use rutmf::usage::ProductUsage;
//! use std::str::FromStr;
//!
//! let credit = Decimal::from_str("-14.81481468").unwrap();
//! let vat = Decimal::from_str("0.19").unwrap();
//! // `normalize` drops the scale the multiplication adds: 19, not 19.00.
//! let tax_rate = (vat * Decimal::ONE_HUNDRED).normalize();
//!
//! let usage = ProductUsage::builder()
//!     .usage_product_price(vec![ProductPrice::builder()
//!         .price_type("usage")
//!         .price(Price::builder()
//!             .duty_free_amount(Money::new("EUR", credit))
//!             .tax_rate(tax_rate)
//!             .build())
//!         .build()])
//!     .build();
//!
//! let json = serde_json::to_string(&usage).unwrap();
//! assert!(json.contains(r#""dutyFreeAmount":{"unit":"EUR","value":-14.81481468}"#));
//! assert!(json.contains(r#""taxRate":19"#));
//!
//! let back: ProductUsage = serde_json::from_str(&json).unwrap();
//! let price = back.usage_product_price.unwrap()[0].price.clone().unwrap();
//! assert_eq!(price.duty_free_amount.unwrap().value, Some(credit));
//! assert_eq!(price.tax_rate, Some(Decimal::ONE_HUNDRED * vat));
//! ```
//!
//! # Correcting rated usage
//!
//! TMF635 declares `PATCH` and `DELETE` on a usage record, so the protocol lets
//! a client rewrite one. A billing system usually must not: a rated record is
//! the evidence a bill was built from. Correct it by recording a new one with
//! status [`Corrected`](ProductUsageStatus::Corrected) and moving the old one to
//! [`Superseded`](ProductUsageStatus::Superseded) — the only change the old
//! record then needs. A server that wants that enforced refuses the rest in its
//! store; the serving guide shows how.
//!
//! # Referring to a usage record
//!
//! TMF635 declares no `ProductUsageRef`, so `Ref<ProductUsage>` is the generic v5
//! reference: `{"@type": "EntityRef", "@referredType": "ProductUsage", …}`. With
//! the `bill` feature, [`AppliedCustomerBillingRate::product_usages`] reads the
//! usage a bill line charges for.
//!
//! [`AppliedCustomerBillingRate::product_usages`]: crate::bill::AppliedCustomerBillingRate::product_usages

mod product_usage;

pub use product_usage::{
    ProductUsage, ProductUsageCreate, ProductUsageExportJobCreate, ProductUsageStatus,
    ProductUsageUpdate,
};
