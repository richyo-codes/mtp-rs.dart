# dart_mtp_rs

Discover USB MTP devices, browse storage, and transfer files from Flutter
desktop apps. This package binds [mtp-rs](https://github.com/vdavid/mtp-rs)
0.38.1 through Flutter Rust Bridge. The build hook compiles the pinned Rust
source and bundles the native library with the app. Users do not need
Homebrew, libmtp, or Rust installed to run the bundled app.

## Install

Run `flutter pub add dart_mtp_rs` in a Flutter project. Building requires
Flutter 3.44 or later, Dart 3.12.2 or later, the target desktop toolchain,
Git, and [rustup](https://rustup.rs/) with Cargo on PATH. The first build
needs network access for Rust 1.93.1, the target components, and Cargo
dependencies. Generated Dart and Rust bindings ship in the package.

## Browse a device

Enable file transfer on the device and unlock it if necessary. Pass the
location ID of a discovery result to open that device. A device may have
multiple storage areas, each with its own root.

```dart
import 'package:dart_mtp_rs/dart_mtp_rs.dart';

Future<List<ObjectInfoDto>> listFirstRoot() async {
  await RustLib.init(); // Initialize once at application startup.
  final devices = listDevices();
  if (devices.isEmpty) return [];

  final handle = openDeviceByLocation(locationId: devices.first.locationId);
  try {
    final storages = listStorages(handle: handle);
    if (storages.isEmpty) return [];
    return listObjects(handle: handle, storageId: storages.first.id);
  } finally {
    closeDevice(handle: handle);
  }
}
```

Keep device handles, storage IDs, and object handles as distinct `BigInt`
values. Omit `parentHandle` to list a storage root. To descend, pass the
folder's object handle as `parentHandle` while the session is open.

## Transfers

After initialization, device calls block the calling isolate. Avoid long
transfers on the UI isolate. Check `capabilities(handle: handle)` before
requesting optional operations. `downloadObject` and `uploadObject` buffer
a whole file. For large downloads, use `readObjectRange` if the device
supports partial downloads. Advance the offset by the number of bytes
returned and stop at EOF.

The [example](example/README.md) demonstrates listing, reading, writing,
renaming, moving, copying, and deleting objects. Test writes with expendable
files. The example requires Flutter 3.47 or later.

## Desktop setup

- **macOS** uses direct USB access. For a sandboxed app, add
  `<key>com.apple.security.device.usb</key><true/>` to both the debug/profile
  and release entitlements. Another client, including the system camera
  service, may already have claimed the device.
- **Linux** requires permission to access the USB device. Close competing
  MTP clients and release any GVFS or KDE mount before opening a session.
- **Windows** uses the upstream high-level Windows Portable Devices backend.

Desktop builds check that the bridge loads. Physical device behavior depends
on the host, device firmware, and USB permissions. Mobile and web targets
are outside this release.

## Attribution and license

David Veszelovszki created [mtp-rs](https://github.com/vdavid/mtp-rs).
This package provides the Dart bindings and Flutter native asset integration.
The bindings are available under MIT or Apache-2.0, at your option.
