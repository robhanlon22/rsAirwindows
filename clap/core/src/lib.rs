//! Common CLAP child-window lifetime and parameter gesture delivery.
//! Editors, scale policies, timer negotiation and DSP live in each product.
#![forbid(unsafe_code)]

mod child;
mod gestures;

pub use child::{Child, preferred_api, supports};
pub use gestures::Gestures;
