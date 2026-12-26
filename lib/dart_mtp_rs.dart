/// Synchronous USB MTP operations backed by Rust.
///
/// Await `RustLib.init()` before discovery. Pair each successful open with
/// [closeDevice] and keep blocking transfers off the UI isolate.
library;

export 'src/rust/api/mtp.dart';
export 'src/rust/frb_generated.dart' show RustLib;
