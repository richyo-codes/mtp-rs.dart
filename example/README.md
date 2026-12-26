# MTP desktop browser

Install Flutter 3.47 or newer, rustup, Git, and the desktop toolchain.
Run `flutter pub get` here, then `flutter run -d macos`, `flutter run -d linux`,
or `flutter run -d windows` on the matching host.

Connect an unlocked MTP device with a USB data cable. Select a device and
storage, browse nested folders, and compare a downloaded test file with its
original. Use small files because the example buffers transfers in memory.
Only try rename, move, or delete with disposable data.

The macOS runner enables sandbox USB access. For manual transfers, use local
paths the app can access inside its sandbox. If opening fails, check whether
another application owns the device. Disconnect and reconnect before retrying.
