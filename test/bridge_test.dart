import 'dart:io';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:dart_mtp_rs/dart_mtp_rs.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('load the native MTP client without a USB device', () async {
    // Flutter test places native assets outside the Linux loader search path.
    await RustLib.init(
      externalLibrary: Platform.isLinux
          ? ExternalLibrary.open(
              'build/native_assets/linux/librust_lib_dart_mtp_rs.so',
            )
          : null,
    );
    addTearDown(RustLib.dispose);
    expect(
      () => deviceInfo(handle: BigInt.zero),
      throwsA('unknown device handle 0'),
    );
  });
}
