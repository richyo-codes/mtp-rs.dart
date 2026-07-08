import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

import 'dart_mtp_rs_platform_interface.dart';

/// An implementation of [DartMtpRsPlatform] that uses method channels.
class MethodChannelDartMtpRs extends DartMtpRsPlatform {
  /// The method channel used to interact with the native platform.
  @visibleForTesting
  final methodChannel = const MethodChannel('dart_mtp_rs');

  @override
  Future<String?> getPlatformVersion() async {
    final version = await methodChannel.invokeMethod<String>(
      'getPlatformVersion',
    );
    return version;
  }
}
