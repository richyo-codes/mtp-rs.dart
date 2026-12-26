# dart_mtp_rs

[![pub.dev](https://img.shields.io/pub/v/dart_mtp_rs.svg)](https://pub.dev/packages/dart_mtp_rs)

A USB Media Transfer Protocol (MTP) client for Flutter on **Linux, macOS,
and Windows**. Discover connected devices, browse folders, and transfer files.

[API reference](https://pub.dev/documentation/dart_mtp_rs/latest/) ·
[Example app](https://github.com/richyo-codes/mtp-rs.dart/tree/master/example)

## Install

```sh
flutter pub add dart_mtp_rs
```

To build your app, install Flutter 3.44 or later with Dart 3.12.2 or later,
the desktop toolchain for your platform, Git, and [rustup](https://rustup.rs/).
Make sure Cargo is on your PATH.

The first build needs network access to download Rust 1.93.1, target
components, and Cargo dependencies. The build hook compiles the native
library and bundles it with your app. Users can run the app without
installing Rust, Homebrew, or libmtp.

## Browse a device

Connect a device with a USB data cable, unlock it, and enable file transfer.
Initialize the bridge once at startup. This example lists the files and
folders at the root of the first storage area on the first device.

```dart
import 'package:dart_mtp_rs/dart_mtp_rs.dart';
import 'package:flutter/foundation.dart';

Future<void> main() async {
  await RustLib.init();
  for (final object in listFirstRoot()) {
    debugPrint(object.filename);
  }
}

List<ObjectInfoDto> listFirstRoot() {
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

The example app demonstrates listing, reading, writing,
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

This package uses Flutter Rust Bridge to expose
[mtp-rs](https://github.com/vdavid/mtp-rs) 0.38.1 by David Veszelovszki.
The Dart bindings and native asset integration are available under
[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
