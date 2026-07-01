use std::sync::Arc;

use parking_lot::Mutex;

use crate::models::{AppData, Settings};
use crate::storage::{DataPaths, load_data, load_settings, save_data, save_settings};

pub struct AppState {
    inner: Mutex<StateInner>,
}

pub(crate) struct StateInner {
    pub paths: DataPaths,
    pub data: AppData,
    pub settings: Settings,
}

impl AppState {
    pub fn new(portable: bool, profile: &str) -> Result<Self, String> {
        let paths = DataPaths::resolve(portable, profile).map_err(|e: crate::error::AppError| e.to_string())?;
        paths.ensure_dirs().map_err(|e| e.to_string())?;
        let settings = load_settings(&paths);
        let portable = portable || settings.portable;
        let paths = DataPaths::resolve(portable, profile).map_err(|e| e.to_string())?;
        paths.ensure_dirs().map_err(|e| e.to_string())?;
        let data = load_data(&paths);
        Ok(Self {
            inner: Mutex::new(StateInner {
                paths,
                data,
                settings,
            }),
        })
    }

    pub fn read<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&StateInner) -> R,
    {
        f(&self.inner.lock())
    }

    pub fn with_mut<F, R>(&self, f: F) -> Result<R, String>
    where
        F: FnOnce(&mut StateInner) -> Result<R, String>,
    {
        let mut guard = self.inner.lock();
        f(&mut guard)
    }

    pub fn persist(&self) -> Result<(), String> {
        let guard = self.inner.lock();
        save_data(&guard.paths, &guard.data).map_err(|e| e.to_string())?;
        save_settings(&guard.paths, &guard.settings).map_err(|e| e.to_string())?;
        Ok(())
    }
}

pub type SharedState = Arc<AppState>;
