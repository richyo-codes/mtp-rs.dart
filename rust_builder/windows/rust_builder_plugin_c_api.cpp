#include "include/rust_builder/rust_builder_plugin_c_api.h"

#include <flutter/plugin_registrar_windows.h>

#include "rust_builder_plugin.h"

void RustBuilderPluginCApiRegisterWithRegistrar(
    FlutterDesktopPluginRegistrarRef registrar) {
  rust_builder::RustBuilderPlugin::RegisterWithRegistrar(
      flutter::PluginRegistrarManager::GetInstance()
          ->GetRegistrar<flutter::PluginRegistrarWindows>(registrar));
}
