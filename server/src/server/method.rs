//! File:           server/method.rs
//! Description:    Defines Method enum and associated methods
//! Programmer:     Eyassu Mongalo
//! Created:        2026-11-02
//!
//! # Revisions
//! - Eyassu Mongalo 2026-11-07 Derive Debug trait for Method
use super::error::{Error, ErrorKind};

/// Method enum for use in Request
#[non_exhaustive]
#[derive(Debug)]
pub enum Method {
	Get,
}

impl TryFrom<&str> for Method {
	type Error = Error;
	/// Method::try_from<&str>: Builds a method from a string
	///
	/// # Preconditions
	/// a valid string is provided
	///
	/// # Postconditions
	/// A method will be build or an error returned
	///
	/// # Errors
	/// string not matching any of the available methods will return an InvalidMethod error
	///
	/// # Panics
	/// Never panics.
	fn try_from(value: &str) -> Result<Self, Self::Error> {
		match value {
			"GET" => Ok(Method::Get),
			_ => Err(Error::new(ErrorKind::InvalidMethod))
		}
	}
}





