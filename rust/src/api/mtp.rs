use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use bytes::Bytes;
use mtp_rs::{
    Capabilities, DateTime, DeviceInfo, MtpDevice, NewObjectInfo, ObjectFormat, ObjectHandle,
    StorageId, StorageInfo,
};

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSummary {
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial_number: Option<String>,
    pub location_id: u64,
    pub speed_mbps: Option<u32>,
    pub match_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfoDto {
    pub manufacturer: String,
    pub model: String,
    pub serial_number: String,
    pub device_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilitiesDto {
    pub can_upload: bool,
    pub can_delete: bool,
    pub can_rename: bool,
    pub can_move: bool,
    pub can_copy: bool,
    pub can_create_folder: bool,
    pub supports_partial_download: bool,
    pub supports_thumbnails: bool,
    pub supports_events: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateTimeDto {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageInfoDto {
    pub id: u64,
    pub description: String,
    pub volume_identifier: String,
    pub total_capacity: u64,
    pub free_space: u64,
    pub is_writable: bool,
    pub storage_type: String,
    pub filesystem_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectInfoDto {
    pub handle: u64,
    pub storage_id: u64,
    pub parent: u64,
    pub filename: String,
    pub size: u64,
    pub format_code: u16,
    pub created: Option<DateTimeDto>,
    pub modified: Option<DateTimeDto>,
    pub image_width: u32,
    pub image_height: u32,
    pub is_folder: bool,
}

struct DeviceRegistry {
    next_id: u64,
    devices: HashMap<u64, MtpDevice>,
}

static REGISTRY: OnceLock<Mutex<DeviceRegistry>> = OnceLock::new();

fn registry() -> &'static Mutex<DeviceRegistry> {
    REGISTRY.get_or_init(|| Mutex::new(DeviceRegistry::new()))
}

impl DeviceRegistry {
    fn new() -> Self {
        Self {
            next_id: 0,
            devices: HashMap::new(),
        }
    }

    fn insert(&mut self, device: MtpDevice) -> u64 {
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let id = self.next_id;
        self.devices.insert(id, device);
        id
    }

    fn clone_device(&self, id: u64) -> Result<MtpDevice, String> {
        self.devices
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("unknown device handle {id}"))
    }

    fn remove_device(&mut self, id: u64) -> Result<MtpDevice, String> {
        self.devices
            .remove(&id)
            .ok_or_else(|| format!("unknown device handle {id}"))
    }
}

fn map_speed(speed: Option<mtp_rs::UsbSpeed>) -> Option<u32> {
    match speed {
        Some(mtp_rs::UsbSpeed::Low) => Some(1),
        Some(mtp_rs::UsbSpeed::Full) => Some(12),
        Some(mtp_rs::UsbSpeed::High) => Some(480),
        Some(mtp_rs::UsbSpeed::Super) => Some(5_000),
        Some(mtp_rs::UsbSpeed::SuperPlus) => Some(10_000),
        None => None,
    }
}

fn map_datetime(value: Option<DateTime>) -> Option<DateTimeDto> {
    value.map(|dt| DateTimeDto {
        year: dt.year,
        month: dt.month,
        day: dt.day,
        hour: dt.hour,
        minute: dt.minute,
        second: dt.second,
    })
}

fn map_device_info(info: &DeviceInfo) -> DeviceInfoDto {
    DeviceInfoDto {
        manufacturer: info.manufacturer.clone(),
        model: info.model.clone(),
        serial_number: info.serial_number.clone(),
        device_version: info.device_version.clone(),
    }
}

fn map_capabilities(info: &Capabilities) -> CapabilitiesDto {
    CapabilitiesDto {
        can_upload: info.can_upload,
        can_delete: info.can_delete,
        can_rename: info.can_rename,
        can_move: info.can_move,
        can_copy: info.can_copy,
        can_create_folder: info.can_create_folder,
        supports_partial_download: info.supports_partial_download,
        supports_thumbnails: info.supports_thumbnails,
        supports_events: info.supports_events,
    }
}

fn map_storage_info(info: &StorageInfo) -> StorageInfoDto {
    StorageInfoDto {
        id: info.id.0,
        description: info.description.clone(),
        volume_identifier: info.volume_identifier.clone(),
        total_capacity: info.total_capacity,
        free_space: info.free_space,
        is_writable: info.is_writable,
        storage_type: format!("{:?}", info.storage_type),
        filesystem_type: format!("{:?}", info.filesystem_type),
    }
}

fn map_object_info(info: &mtp_rs::ObjectInfo) -> ObjectInfoDto {
    ObjectInfoDto {
        handle: info.handle.0,
        storage_id: info.storage_id.0,
        parent: info.parent.0,
        filename: info.filename.clone(),
        size: info.size,
        format_code: info.format.0,
        created: map_datetime(info.created),
        modified: map_datetime(info.modified),
        image_width: info.image_width,
        image_height: info.image_height,
        is_folder: info.is_folder(),
    }
}

fn map_summary(info: mtp_rs::transport::nusb::UsbDeviceInfo) -> DeviceSummary {
    let speed_mbps = map_speed(info.speed);
    DeviceSummary {
        vendor_id: info.vendor_id,
        product_id: info.product_id,
        manufacturer: info.manufacturer,
        product: info.product,
        serial_number: info.serial_number,
        location_id: info.location_id,
        speed_mbps,
        match_reason: info.match_reason.as_str().to_string(),
    }
}

fn device_from_registry(handle: u64) -> Result<MtpDevice, String> {
    let guard = registry()
        .lock()
        .map_err(|_| "device registry is poisoned".to_string())?;
    guard.clone_device(handle)
}

#[flutter_rust_bridge::frb(sync)]
pub fn list_devices() -> Result<Vec<DeviceSummary>, String> {
    mtp_rs::transport::nusb::NusbTransport::list_mtp_devices()
        .map(|items| items.into_iter().map(map_summary).collect())
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn open_first_device() -> Result<u64, String> {
    let device =
        futures::executor::block_on(MtpDevice::open_first()).map_err(|err| err.to_string())?;
    let mut guard = registry()
        .lock()
        .map_err(|_| "device registry is poisoned".to_string())?;
    Ok(guard.insert(device))
}

#[flutter_rust_bridge::frb(sync)]
pub fn open_device_by_location(location_id: u64) -> Result<u64, String> {
    let device = futures::executor::block_on(MtpDevice::open_by_location(location_id))
        .map_err(|err| err.to_string())?;
    let mut guard = registry()
        .lock()
        .map_err(|_| "device registry is poisoned".to_string())?;
    Ok(guard.insert(device))
}

#[flutter_rust_bridge::frb(sync)]
pub fn open_device_by_serial(serial_number: String) -> Result<u64, String> {
    let device = futures::executor::block_on(MtpDevice::open_by_serial(&serial_number))
        .map_err(|err| err.to_string())?;
    let mut guard = registry()
        .lock()
        .map_err(|_| "device registry is poisoned".to_string())?;
    Ok(guard.insert(device))
}

#[flutter_rust_bridge::frb(sync)]
pub fn close_device(handle: u64) -> Result<(), String> {
    let device = {
        let mut guard = registry()
            .lock()
            .map_err(|_| "device registry is poisoned".to_string())?;
        guard.remove_device(handle)?
    };
    futures::executor::block_on(device.close()).map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn device_info(handle: u64) -> Result<DeviceInfoDto, String> {
    let device = device_from_registry(handle)?;
    Ok(map_device_info(device.device_info()))
}

#[flutter_rust_bridge::frb(sync)]
pub fn capabilities(handle: u64) -> Result<CapabilitiesDto, String> {
    let device = device_from_registry(handle)?;
    Ok(map_capabilities(device.capabilities()))
}

#[flutter_rust_bridge::frb(sync)]
pub fn list_storages(handle: u64) -> Result<Vec<StorageInfoDto>, String> {
    let device = device_from_registry(handle)?;
    let storages = futures::executor::block_on(device.storages()).map_err(|err| err.to_string())?;
    Ok(storages
        .into_iter()
        .map(|storage| map_storage_info(storage.info()))
        .collect())
}

#[flutter_rust_bridge::frb(sync)]
pub fn list_objects(
    handle: u64,
    storage_id: u64,
    parent_handle: Option<u64>,
) -> Result<Vec<ObjectInfoDto>, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    let parent = parent_handle.map(ObjectHandle);
    let objects =
        futures::executor::block_on(storage.list_objects(parent)).map_err(|err| err.to_string())?;
    Ok(objects
        .into_iter()
        .map(|obj| map_object_info(&obj))
        .collect())
}

#[flutter_rust_bridge::frb(sync)]
pub fn object_info(
    handle: u64,
    storage_id: u64,
    object_handle: u64,
) -> Result<ObjectInfoDto, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    let info = futures::executor::block_on(storage.get_object_info(ObjectHandle(object_handle)))
        .map_err(|err| err.to_string())?;
    Ok(map_object_info(&info))
}

#[flutter_rust_bridge::frb(sync)]
pub fn download_object(
    handle: u64,
    storage_id: u64,
    object_handle: u64,
) -> Result<Vec<u8>, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.download_to_vec(ObjectHandle(object_handle)))
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn read_object_range(
    handle: u64,
    storage_id: u64,
    object_handle: u64,
    offset: u64,
    length: u32,
) -> Result<Vec<u8>, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.read_range(ObjectHandle(object_handle), offset, length))
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn download_thumbnail(
    handle: u64,
    storage_id: u64,
    object_handle: u64,
) -> Result<Vec<u8>, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.thumbnail(ObjectHandle(object_handle)))
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn upload_object(
    handle: u64,
    storage_id: u64,
    parent_handle: Option<u64>,
    filename: String,
    data: Vec<u8>,
    format_code: Option<u16>,
) -> Result<u64, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    let info = match format_code {
        Some(code) => NewObjectInfo::with_format(&filename, data.len() as u64, ObjectFormat(code)),
        None => NewObjectInfo::file(&filename, data.len() as u64),
    };
    let stream = futures::stream::iter([Ok::<Bytes, std::io::Error>(Bytes::from(data))]);
    futures::executor::block_on(storage.upload(parent_handle.map(ObjectHandle), info, stream))
        .map(|object_handle| object_handle.0)
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn create_folder(
    handle: u64,
    storage_id: u64,
    parent_handle: Option<u64>,
    name: String,
) -> Result<u64, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.create_folder(parent_handle.map(ObjectHandle), &name))
        .map(|object_handle| object_handle.0)
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn delete_object(handle: u64, storage_id: u64, object_handle: u64) -> Result<(), String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.delete(ObjectHandle(object_handle)))
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn rename_object(
    handle: u64,
    storage_id: u64,
    object_handle: u64,
    new_name: String,
) -> Result<(), String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.rename(ObjectHandle(object_handle), &new_name))
        .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn move_object(
    handle: u64,
    storage_id: u64,
    object_handle: u64,
    new_parent_handle: u64,
    new_storage_id: Option<u64>,
) -> Result<(), String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.move_object(
        ObjectHandle(object_handle),
        ObjectHandle(new_parent_handle),
        new_storage_id.map(StorageId),
    ))
    .map_err(|err| err.to_string())
}

#[flutter_rust_bridge::frb(sync)]
pub fn copy_object(
    handle: u64,
    storage_id: u64,
    object_handle: u64,
    new_parent_handle: u64,
    new_storage_id: Option<u64>,
) -> Result<u64, String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.copy_object(
        ObjectHandle(object_handle),
        ObjectHandle(new_parent_handle),
        new_storage_id.map(StorageId),
    ))
    .map(|object_handle| object_handle.0)
    .map_err(|err| err.to_string())
}
