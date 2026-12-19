use std::sync::atomic::AtomicUsize;

use anyhow::{anyhow, Result};
use parking_lot::Mutex;

use macropad_core::config::{AppPaths, ConfigStore, LoadedConfig};
use macropad_core::usb::{find_device, HidDevice};

use crate::agent::HotkeyAgent;
use crate::dto::{DeviceStatusDto, SnapshotDto};

pub struct AppState {
    pub store: ConfigStore,
    pub loaded: Mutex<LoadedConfig>,
    pub device: Mutex<DeviceStatusDto>,
    pub agent: Mutex<Option<HotkeyAgent>>,
    pub active_layer: AtomicUsize,
    pub readback: Mutex<Option<SnapshotDto>>,
    pub backup_path: Mutex<Option<String>>,
    pub warnings: Mutex<Vec<String>>,
}

impl AppState {
    pub fn new() -> Result<Self> {
        let root = dirs::data_dir()
            .ok_or_else(|| anyhow!("не найдена папка данных пользователя"))?
            .join("MacroPadStudio");
        let store = ConfigStore::new(AppPaths::from_root(root));
        let (loaded, warnings) = store.load_recovering();
        let device = detect_status();

        Ok(Self {
            store,
            loaded: Mutex::new(loaded),
            device: Mutex::new(device),
            agent: Mutex::new(None),
            active_layer: AtomicUsize::new(0),
            readback: Mutex::new(None),
            backup_path: Mutex::new(None),
            warnings: Mutex::new(warnings),
        })
    }

    pub fn detect_status(&self) -> DeviceStatusDto {
        let mut status = detect_status();
        if status.connected {
            match HidDevice::open() {
                Ok(_) => {
                    status.can_read = self.device.lock().can_read;
                }
                Err(error) => {
                    status.connected = false;
                    status.can_read = false;
                    status.error = Some(format!(
                        "Не удалось открыть vendor-интерфейс: {error}. Закройте вендорскую утилиту."
                    ));
                }
            }
        }
        status
    }

    pub fn close_to_tray(&self) -> bool {
        self.loaded.lock().draft.settings.close_to_tray
    }
}

pub fn detect_status() -> DeviceStatusDto {
    match find_device() {
        Ok(Some(info)) => DeviceStatusDto {
            connected: true,
            vendor_id: format!("{:04x}", info.vendor_id),
            product_id: format!("{:04x}", info.product_id),
            model: "6-1".into(),
            layers: 1,
            transport: "hidapi".into(),
            can_read: false,
            error: None,
        },
        Ok(None) => DeviceStatusDto::offline(Some(
            "Макропад не найден. Подключите его по USB (лучше A-to-C).".into(),
        )),
        Err(error) => DeviceStatusDto::offline(Some(error.to_string())),
    }
}
