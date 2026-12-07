//! File:           server/error.rs
//! Description:    Defines Error struct
//! Programmer:     Eyassu Mongalo, Sean Crosby, Caleb Neil
//! Created:        2026-11-02
//!
//! # Revisions
//! - Caleb Neil     2026-11-14 Add error for NotFound as well as kind method
//! - Caleb Neil     2026-12-05 Add TooManyRequests error
/// Custom result type for use in this crate
pub type Result<T> = std::result::Result<T, Error>;


/// Custom Error type that defines what errors look like
/// [`new`]: Error::new
/// [`kind`]: Error::new
#[derive(Debug)]
pub struct Error {
	inner: ErrorKind,
}
/// Error enum to define the different errors possible
#[derive(Debug)]
#[non_exhaustive]
pub enum ErrorKind {
	InvalidMethod,						// 405
	InvalidRequest,						// 400
	PermissionDenied,					// 403
	NotFound,							// 404
	TooManyRequests {retry_after: u64}, // 429
	IO(std::io::Error),					// 500
}


impl From<std::io::Error> for Error {
	/// Error::from<std::io::Error>: Conversion type to allow io errors to be treated as our custom error type
	///
	/// # Preconditions
	/// IO error
	///
	/// # Postconditions
	/// An Error is build
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	fn from(err: std::io::Error) -> Self {
		Self {
			inner: ErrorKind::IO(err)
		}
	}
}


impl Error {
	/// Error::new: builds a new error from an ErrorKind
	///
	/// # Preconditions
	/// ErrorKind
	///
	/// # Postconditions
	/// An Error is built
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	pub fn new(inner: ErrorKind) -> Self {
		Self {inner}
	}

	/// Error::kind: returns a reference to the kind of error it is
	///
	/// # Preconditions
	/// Must be called on an Error object
	///
	/// # Postconditions
	/// A reference to an ErrorKind is returned
	///
	/// # Errors
	/// None
	///
	/// # Panics
	/// Never panics.
	pub fn kind(&self) -> &ErrorKind {
		&self.inner
	}
}

