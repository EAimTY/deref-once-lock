#![doc = include_str!("../README.md")]

use std::{
    fmt::{Debug, Error as FmtError, Formatter},
    ops::{Deref, DerefMut},
    sync::OnceLock as StdOnceLock,
};

/// A [`std::sync::OnceLock`] wrapper that dereferences to its initialized value.
///
/// This type is `#[repr(transparent)]` over [`std::sync::OnceLock`], so it has
/// the same layout and ABI and is transmute-able in unsafe code.
#[repr(transparent)]
#[derive(Clone, PartialEq, Eq)]
pub struct OnceLock<T>(StdOnceLock<T>);

impl<T> OnceLock<T> {
    /// Creates a new uninitialized cell.
    #[must_use]
    pub const fn new() -> Self {
        Self(StdOnceLock::new())
    }

    /// Gets a reference to the underlying value.
    ///
    /// Returns `None` if the cell is uninitialized.
    pub fn get(&self) -> Option<&T> {
        self.0.get()
    }

    /// Gets a mutable reference to the underlying value.
    ///
    /// Returns `None` if the cell is uninitialized.
    pub fn get_mut(&mut self) -> Option<&mut T> {
        self.0.get_mut()
    }

    /// Initializes the cell with `value`.
    ///
    /// Returns `Ok(())` if the cell was uninitialized, or `Err(value)` if it
    /// was already initialized.
    pub fn set(&self, value: T) -> Result<(), T> {
        self.0.set(value)
    }

    /// Gets the value, initializing it with `f` if the cell was uninitialized.
    pub fn get_or_init<F>(&self, f: F) -> &T
    where
        F: FnOnce() -> T,
    {
        self.0.get_or_init(f)
    }

    /// Consumes the cell, returning the wrapped value if initialized.
    pub fn into_inner(self) -> Option<T> {
        self.0.into_inner()
    }

    /// Takes the value out of the cell, leaving it uninitialized.
    pub fn take(&mut self) -> Option<T> {
        self.0.take()
    }
}

impl<T> Default for OnceLock<T> {
    /// Creates a new uninitialized cell.
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Debug> Debug for OnceLock<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), FmtError> {
        self.0.fmt(f)
    }
}

impl<T> From<T> for OnceLock<T> {
    /// Creates a new cell initialized with `value`.
    fn from(value: T) -> Self {
        Self(StdOnceLock::from(value))
    }
}

impl<T> Deref for OnceLock<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.get()
            .expect("OnceLock dereferenced before initialization")
    }
}

impl<T> DerefMut for OnceLock<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.get_mut()
            .expect("OnceLock mutably dereferenced before initialization")
    }
}

#[cfg(test)]
mod tests {
    use super::OnceLock;
    use std::sync::OnceLock as StdOnceLock;

    #[test]
    fn derefs_to_initialized_value() {
        let cell = OnceLock::from(String::from("ready"));

        assert_eq!(cell.len(), 5);
        assert_eq!(&*cell, "ready");
    }

    #[test]
    fn set_matches_once_lock_shape() {
        let cell = OnceLock::<i32>::new();

        assert_eq!(cell.set(1), Ok(()));
        assert_eq!(cell.set(2), Err(2));
        assert_eq!(cell.get(), Some(&1));
    }

    #[test]
    fn get_or_init_runs_one_initializer() {
        let cell = OnceLock::<i32>::new();
        let mut calls = 0;

        assert_eq!(
            cell.get_or_init(|| {
                calls += 1;
                7
            }),
            &7
        );
        assert_eq!(cell.get_or_init(|| unreachable!()), &7);

        assert_eq!(calls, 1);
    }

    #[test]
    fn mutable_api_matches_once_lock_shape() {
        let mut cell = OnceLock::from(39);

        *cell += 3;

        assert_eq!(cell.take(), Some(42));
        assert_eq!(cell.into_inner(), None);
    }

    #[test]
    fn debug_matches_inner_once_lock() {
        let cell = OnceLock::from(42);
        let inner = StdOnceLock::from(42);

        assert_eq!(format!("{cell:?}"), format!("{inner:?}"));
    }
}
