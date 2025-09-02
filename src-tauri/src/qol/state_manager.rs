use log::info;
use parking_lot::{RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Poison-safe wrapper around a RwLock-managed state.
///
/// - Recovers from poisoning by taking the inner guard from the PoisonError.
/// - Generic over any `T: Send + Sync + 'static` so it can be used with multiple states.
#[derive(Debug)]
pub struct PoisonSafe<T> {
    inner: RwLock<T>,
}

impl<T> PoisonSafe<T> {
    pub fn new(value: T) -> Self {
        info!(
            "Creating new state with type: {}",
            std::any::type_name::<T>()
        );
        Self {
            inner: RwLock::new(value),
        }
    }

    /// Read access with automatic poison recovery.
    pub fn read(&self) -> RwLockReadGuard<'_, T> {
        info!(
            "Reading from state with type: {}",
            std::any::type_name::<T>()
        );
        // `parking_lot::RwLock` never panics on poison
        self.inner.read()
    }

    /// Write access with automatic poison recovery.
    pub fn write(&self) -> RwLockWriteGuard<'_, T> {
        info!("Writing to state with type: {}", std::any::type_name::<T>());
        self.inner.write()
    }

    /// Replace the entire inner state value.
    pub fn replace(&self, value: T) {
        let mut guard = self.write();
        info!(
            "Replacing state value: state_type={}",
            std::any::type_name::<T>()
        );
        *guard = value;
    }
}

/// Convenience helpers to operate on managed state via closures, using `AppHandle::try_state`.
pub mod access {
    use super::PoisonSafe;
    use tauri::{AppHandle, Manager};

    /// Read-only access helper. Returns `None` if the state isn't managed.
    pub fn with_read<T, R, F>(app: &AppHandle, f: F) -> Option<R>
    where
        T: Send + Sync + 'static,
        F: FnOnce(&T) -> R,
    {
        let state = app.try_state::<PoisonSafe<T>>()?;
        let guard = state.read();
        Some(f(&guard))
    }

    /// Mutable access helper. Returns `None` if the state isn't managed.
    pub fn with_write<T, R, F>(app: &AppHandle, f: F) -> Option<R>
    where
        T: Send + Sync + 'static,
        F: FnOnce(&mut T) -> R,
    {
        let state = app.try_state::<PoisonSafe<T>>()?;
        let mut guard = state.write();
        Some(f(&mut guard))
    }
}
