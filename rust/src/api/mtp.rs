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

/// A discovery result. Open the device by location or serial number.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceSummary {
    /// USB vendor identifier.
    pub vendor_id: u16,
    /// USB product identifier.
    pub product_id: u16,
    /// Manufacturer reported by the device.
    pub manufacturer: Option<String>,
    /// Product name from the USB descriptor, when available.
    pub product: Option<String>,
    /// Serial number reported by the device.
    pub serial_number: Option<String>,
    /// Location token for opening this attachment. Rediscover after reconnecting.
    pub location_id: u64,
    /// Negotiated USB link speed in megabits per second, when known.
    pub speed_mbps: Option<u32>,
    /// How the discovery backend identified this MTP candidate.
    pub match_reason: String,
}

/// Identity and firmware details reported by an open device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfoDto {
    /// Manufacturer reported by the device.
    pub manufacturer: String,
    /// Device model reported over MTP.
    pub model: String,
    /// Serial number reported by the device.
    pub serial_number: String,
    /// Version string reported by the device firmware.
    pub device_version: String,
}

/// Operations advertised by the current MTP device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilitiesDto {
    /// Whether the device accepts file uploads.
    pub can_upload: bool,
    /// Whether the device supports deleting objects.
    pub can_delete: bool,
    /// Whether the device supports renaming objects.
    pub can_rename: bool,
    /// Whether the device supports moving objects.
    pub can_move: bool,
    /// Whether the device can copy an object internally.
    pub can_copy: bool,
    /// Whether the device can create folders.
    pub can_create_folder: bool,
    /// Whether the device supports reading a range within a file.
    pub supports_partial_download: bool,
    /// Whether the device can return object thumbnails.
    pub supports_thumbnails: bool,
    /// Whether the device supports MTP events.
    pub supports_events: bool,
}

/// Date and time reported by the device, without a time zone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateTimeDto {
    /// Calendar year reported by the device.
    pub year: u16,
    /// Calendar month, from 1 to 12.
    pub month: u8,
    /// Day of the month, starting at 1.
    pub day: u8,
    /// Hour on a 24-hour clock.
    pub hour: u8,
    /// Minute within the hour.
    pub minute: u8,
    /// Second within the minute.
    pub second: u8,
}

/// Capacity, access and filesystem information for one storage area.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageInfoDto {
    /// Storage ID to use for object operations on this volume.
    pub id: u64,
    /// Human-readable description of the storage area.
    pub description: String,
    /// Volume label supplied by the device.
    pub volume_identifier: String,
    /// Capacity in bytes reported by the device.
    pub total_capacity: u64,
    /// Available bytes reported by the device.
    pub free_space: u64,
    /// Whether the device reports that this storage accepts writes.
    pub is_writable: bool,
    /// Upstream storage type, such as fixed or removable memory.
    pub storage_type: String,
    /// Filesystem type reported for this volume.
    pub filesystem_type: String,
}

/// Metadata for a file or directory on one storage area.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectInfoDto {
    /// Opaque identifier for this object within the open device.
    pub handle: u64,
    /// Identifier of the storage containing this object.
    pub storage_id: u64,
    /// Parent folder handle or the device root marker for top-level objects.
    pub parent: u64,
    /// File or folder name without a parent path.
    pub filename: String,
    /// File size in bytes, or zero for folders.
    pub size: u64,
    /// Numeric MTP object format code.
    pub format_code: u16,
    /// Creation time if the device supplied a valid value.
    pub created: Option<DateTimeDto>,
    /// Last modification time if the device supplied a valid value.
    pub modified: Option<DateTimeDto>,
    /// Reported image width in pixels.
    pub image_width: u32,
    /// Reported image height in pixels.
    pub image_height: u32,
    /// Whether this object can contain child objects.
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
        _ => None,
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

fn map_summary(info: mtp_rs::mtp::MtpDeviceInfo) -> DeviceSummary {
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

/// Lists USB devices recognized as MTP candidates without opening a session.
#[flutter_rust_bridge::frb(sync)]
pub fn list_devices() -> Result<Vec<DeviceSummary>, String> {
    MtpDevice::list_devices()
        .map(|items| items.into_iter().map(map_summary).collect())
        .map_err(|err| err.to_string())
}

/// Opens the first available device. Close the returned handle after use.
#[flutter_rust_bridge::frb(sync)]
pub fn open_first_device() -> Result<u64, String> {
    let device =
        futures::executor::block_on(MtpDevice::open_first()).map_err(|err| err.to_string())?;
    let mut guard = registry()
        .lock()
        .map_err(|_| "device registry is poisoned".to_string())?;
    Ok(guard.insert(device))
}

/// Opens a device using the location ID from the current discovery results.
#[flutter_rust_bridge::frb(sync)]
pub fn open_device_by_location(location_id: u64) -> Result<u64, String> {
    let device = futures::executor::block_on(MtpDevice::open_by_location(location_id))
        .map_err(|err| err.to_string())?;
    let mut guard = registry()
        .lock()
        .map_err(|_| "device registry is poisoned".to_string())?;
    Ok(guard.insert(device))
}

/// Opens a device by its reported serial number.
#[flutter_rust_bridge::frb(sync)]
pub fn open_device_by_serial(serial_number: String) -> Result<u64, String> {
    let device = futures::executor::block_on(MtpDevice::open_by_serial(&serial_number))
        .map_err(|err| err.to_string())?;
    let mut guard = registry()
        .lock()
        .map_err(|_| "device registry is poisoned".to_string())?;
    Ok(guard.insert(device))
}

/// Closes the MTP session and invalidates its handle.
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

/// Returns identity and firmware information for an open device.
#[flutter_rust_bridge::frb(sync)]
pub fn device_info(handle: u64) -> Result<DeviceInfoDto, String> {
    let device = device_from_registry(handle)?;
    Ok(map_device_info(device.device_info()))
}

/// Reports the operations supported by the device.
#[flutter_rust_bridge::frb(sync)]
pub fn capabilities(handle: u64) -> Result<CapabilitiesDto, String> {
    let device = device_from_registry(handle)?;
    Ok(map_capabilities(device.capabilities()))
}

/// Lists storage areas such as internal storage and removable cards.
#[flutter_rust_bridge::frb(sync)]
pub fn list_storages(handle: u64) -> Result<Vec<StorageInfoDto>, String> {
    let device = device_from_registry(handle)?;
    let storages = futures::executor::block_on(device.storages()).map_err(|err| err.to_string())?;
    Ok(storages
        .into_iter()
        .map(|storage| map_storage_info(storage.info()))
        .collect())
}

/// Lists immediate children. Omit the parent handle for the storage root.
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

/// Reads metadata for a single file or folder by its object handle.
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

/// Reads an entire file into memory. For large files, prefer ranged reads.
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

/// Reads up to the requested number of bytes starting at a byte offset.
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

/// Downloads the thumbnail provided by the device, if available.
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

/// Uploads an in-memory file and returns its new object handle.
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

/// Creates a folder under the given parent or at the storage root.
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

/// Deletes an object on the device. This operation can permanently remove data.
#[flutter_rust_bridge::frb(sync)]
pub fn delete_object(handle: u64, storage_id: u64, object_handle: u64) -> Result<(), String> {
    let device = device_from_registry(handle)?;
    let storage = futures::executor::block_on(device.storage(StorageId(storage_id)))
        .map_err(|err| err.to_string())?;
    futures::executor::block_on(storage.delete(ObjectHandle(object_handle)))
        .map_err(|err| err.to_string())
}

/// Changes the name of an existing file or folder.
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

/// Moves an object to another folder, optionally on another storage area.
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

/// Copies an object and returns the handle of the new copy.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_unknown_handles_without_usb_access() {
        let mut registry = DeviceRegistry::new();
        assert_eq!(
            registry.clone_device(0).err().as_deref(),
            Some("unknown device handle 0")
        );
        assert_eq!(
            registry.remove_device(0).err().as_deref(),
            Some("unknown device handle 0")
        );
    }

    #[test]
    fn preserve_device_time_without_inventing_a_timezone() {
        assert!(map_datetime(None).is_none());
        let time = map_datetime(DateTime::new(2024, 2, 29, 23, 58, 59)).unwrap();
        assert_eq!((time.year, time.month, time.day), (2024, 2, 29));
        assert_eq!((time.hour, time.minute, time.second), (23, 58, 59));
    }
}
