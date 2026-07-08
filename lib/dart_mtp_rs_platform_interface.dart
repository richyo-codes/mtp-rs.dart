import 'package:plugin_platform_interface/plugin_platform_interface.dart';

import 'dart_mtp_rs_method_channel.dart';

abstract class DartMtpRsPlatform extends PlatformInterface {
  /// Constructs a DartMtpRsPlatform.
  DartMtpRsPlatform() : super(token: _token);

  static final Object _token = Object();

  static DartMtpRsPlatform _instance = MethodChannelDartMtpRs();

  /// The default instance of [DartMtpRsPlatform] to use.
  ///
  /// Defaults to [MethodChannelDartMtpRs].
  static DartMtpRsPlatform get instance => _instance;

  /// Platform-specific implementations should set this with their own
  /// platform-specific class that extends [DartMtpRsPlatform] when
  /// they register themselves.
  static set instance(DartMtpRsPlatform instance) {
    PlatformInterface.verifyToken(instance, _token);
    _instance = instance;
  }

  Future<String?> getPlatformVersion() {
    throw UnimplementedError('platformVersion() has not been implemented.');
  }
}
