//! The port commands. Each runs off the main thread.

use std::sync::Arc;

use crate::error::AppResult;
use crate::features::port::dto::PortInventoryInfo;
use crate::features::port::port_inventory_inner;
use crate::paging::PageRequest;
use crate::state::AppState;

/// The port inventory (Req.3): every listener classified as exactly
/// one of managed-orphan / managed-running / re-adopted /
/// not-managed; unmanaged rows are display-only. A page of them (0.5.5
/// J20, W16): `page` none, the first.
///
/// # Errors
///
/// Returns the typed [`AppError`](crate::error::AppError) message on failure.
#[tauri::command]
pub async fn port_inventory(
    state: tauri::State<'_, Arc<AppState>>,
    page: Option<PageRequest>,
) -> AppResult<PortInventoryInfo> {
    crate::ipc::blocking(state.inner(), "port inventory", move |state| {
        port_inventory_inner(state, &page.unwrap_or_default())
    })
    .await
}
