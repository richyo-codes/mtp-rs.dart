#!/usr/bin/env bash
# Use the packaged bridge with a local usb_mtp_client checkout. Keep both
# checkouts free of path overrides and generated runner changes.
set -euo pipefail
client=$(cd "${1:?Pass the path to the usb_mtp_client checkout}" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
case "$(uname -s)" in
  Darwin) target=macos ;;
  Linux) target=linux ;;
  *) echo 'The Flutter adapter supports macOS and Linux.' >&2; exit 1 ;;
esac
cd "$root"
flutter pub publish --to-archive="$work/package.tar.gz" > "$work/archive.log"
tar xzf "$work/package.tar.gz" -C "$work"
ln -s "$client" "$work/client"
cd "$work/example"
cat > pubspec.yaml <<'YAML'
name: dart_mtp_rs_example
publish_to: none
environment:
  sdk: ^3.12.2
dependencies:
  flutter:
    sdk: flutter
  file_selector: ^1.1.0
  material_ui: ^1.1.0
  usb_mtp_client: ^0.1.0
  usb_mtp_client_mtp_rs:
    path: ../client/packages/usb_mtp_client_mtp_rs
dependency_overrides:
  usb_mtp_client:
    path: ../client
  dart_mtp_rs:
    path: ..
flutter:
  uses-material-design: true
YAML
cp "$client"/example/lib/*.dart lib/
mv lib/main.dart lib/browser.dart
cat > lib/main.dart <<'DART'
import 'dart:io';
import 'package:flutter/widgets.dart';
import 'package:usb_mtp_client/usb_mtp_client.dart';
import 'package:usb_mtp_client_mtp_rs/usb_mtp_client_mtp_rs.dart';
import 'browser.dart' as browser;

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  if (UsbSyncPlatform.instance is! MtpRsUsbSync) {
    stderr.writeln('Flutter did not register MtpRsUsbSync');
    exit(1);
  }
  if (Platform.environment['DART_MTP_RS_SMOKE'] == '1') {
    try {
      await UsbSync.listDevices();
      exit(0);
    } catch (error) {
      stderr.writeln(error);
      exit(1);
    }
  }
  browser.main();
}
DART
flutter pub get
if [[ ${2:-} == --run ]]; then
  flutter run -d "$target"
  exit
fi
flutter build "$target" --release --no-pub
export DART_MTP_RS_SMOKE=1
if [[ $target == macos ]]; then
  build/macos/Build/Products/Release/dart_mtp_rs_example.app/Contents/MacOS/dart_mtp_rs_example
else
  "build/linux/$(uname -m | sed 's/x86_64/x64/;s/aarch64/arm64/')/release/bundle/dart_mtp_rs_example"
fi
