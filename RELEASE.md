# Release dart_mtp_rs

The Dart package version lives in `pubspec.yaml`. The Rust bridge crate and
upstream mtp-rs have separate versions. Keep the upstream Git revision in
`rust/Cargo.toml` and commit `rust/Cargo.lock`. The hook builds from source
using `rust/rust-toolchain.toml`. There is no separate binary release.

## Prepare

1. Update the package version and add its exact `## X.Y.Z` heading in
   `CHANGELOG.md`. Run `flutter pub get` and review the example lockfile.
2. When changing the Rust API, regenerate with
   `flutter_rust_bridge_codegen generate --no-auto-upgrade-dependency` using
   version 2.13.0. Document exported functions on their Rust definitions.
3. Run `flutter analyze`, `flutter test`, `(cd rust && cargo test --locked)`,
   and `flutter pub publish --dry-run`. Review the archive file list.
4. On macOS or Linux, run `tool/check_adapter.sh <usb-client-checkout>` to
   build the local usb_mtp_client adapter with this package archive. Add
   `--run` to open its example for device testing. The script uses temporary
   overrides. It leaves the consumer's Git pin unchanged.
5. Push the reviewed commit to the public GitHub repository. Check CI on
   Linux, macOS, and Windows. The manual **Publish Dart package** workflow
   runs the same checks without permission to publish. Download the archive
   artifact from the successful run for the exact release commit.

## First publication

The package owner must create the package on pub.dev. Extract the GitHub
artifact and run `dart pub publish --from-archive=dart_mtp_rs.tar.gz` from
the directory containing the tested archive. Verify the published version
and SHA-256 digest on pub.dev. Do not push a publishing tag for that version.

## Subsequent releases

Configure [pub.dev automated publishing](https://dart.dev/tools/pub/automated-publishing)
for GitHub repository `richyo-codes/mtp-rs.dart`, pattern `dart-v{{version}}`,
and required environment `pub.dev`. Create that protected environment on
GitHub, restrict deployment to release tags and protect the tag namespace.
No long-lived pub token is needed.

Push a matching `dart-vX.Y.Z` tag on the reviewed commit. The tag run validates
metadata, tests the archive and builds each desktop app. Only the final job
receives OIDC permission and uploads the same archive. If a run is interrupted
after upload, check pub.dev before retrying. Published versions are immutable.
