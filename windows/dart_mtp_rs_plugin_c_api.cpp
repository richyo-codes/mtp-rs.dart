#include "include/dart_mtp_rs/dart_mtp_rs_plugin_c_api.h"

#include <flutter/plugin_registrar_windows.h>

#include "dart_mtp_rs_plugin.h"

void DartMtpRsPluginCApiRegisterWithRegistrar(
    FlutterDesktopPluginRegistrarRef registrar) {
  dart_mtp_rs::DartMtpRsPlugin::RegisterWithRegistrar(
      flutter::PluginRegistrarManager::GetInstance()
          ->GetRegistrar<flutter::PluginRegistrarWindows>(registrar));
}
