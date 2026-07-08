#ifndef FLUTTER_PLUGIN_RUST_BUILDER_PLUGIN_H_
#define FLUTTER_PLUGIN_RUST_BUILDER_PLUGIN_H_

#include <flutter/method_channel.h>
#include <flutter/plugin_registrar_windows.h>

#include <memory>

namespace rust_builder {

class RustBuilderPlugin : public flutter::Plugin {
 public:
  static void RegisterWithRegistrar(flutter::PluginRegistrarWindows *registrar);

  RustBuilderPlugin();

  virtual ~RustBuilderPlugin();

  // Disallow copy and assign.
  RustBuilderPlugin(const RustBuilderPlugin&) = delete;
  RustBuilderPlugin& operator=(const RustBuilderPlugin&) = delete;

  // Called when a method is called on this plugin's channel from Dart.
  void HandleMethodCall(
      const flutter::MethodCall<flutter::EncodableValue> &method_call,
      std::unique_ptr<flutter::MethodResult<flutter::EncodableValue>> result);
};

}  // namespace rust_builder

#endif  // FLUTTER_PLUGIN_RUST_BUILDER_PLUGIN_H_
