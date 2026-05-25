use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(target_os = "android")]
mod mobile;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

/// Android: mobile::SecureStorage; Desktop (Windows/Linux/macOS): desktop::SecureStorage
#[cfg(target_os = "android")]
pub use mobile::SecureStorage;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use desktop::SecureStorage;

/// Extensions to access the secure-storage APIs.
pub trait SecureStorageExt<R: Runtime> {
    fn secure_storage(&self) -> &SecureStorage<R>;
}

impl<R: Runtime, T: Manager<R>> crate::SecureStorageExt<R> for T {
    fn secure_storage(&self) -> &SecureStorage<R> {
        self.state::<SecureStorage<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("secure-storage")
        .invoke_handler(tauri::generate_handler![
            commands::set,
            commands::get,
            commands::delete
        ])
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            {
                let secure_storage = mobile::init(app, api)?;
                app.manage(secure_storage);
            }

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                let secure_storage = desktop::init(app, api)?;
                app.manage(secure_storage);
            }

            Ok(())
        })
        .build()
}
