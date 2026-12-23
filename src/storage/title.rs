use crate::core::storage::{StorageError, StorageResult};

pub(super) fn validated_title(title: &str) -> StorageResult<&str> {
    let title = title.trim();
    if title.is_empty() {
        return Err(StorageError::EmptyTitle);
    }
    Ok(title)
}
