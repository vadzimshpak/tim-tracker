use crate::core::storage::{StorageError, StorageResult};

pub enum LoadState<T> {
    Ready(T),
    Error(StorageError),
}

impl<T: Default> Default for LoadState<T> {
    fn default() -> Self {
        Self::Ready(T::default())
    }
}

impl<T> From<StorageResult<T>> for LoadState<T> {
    fn from(result: StorageResult<T>) -> Self {
        match result {
            Ok(data) => Self::Ready(data),
            Err(error) => Self::Error(error),
        }
    }
}
