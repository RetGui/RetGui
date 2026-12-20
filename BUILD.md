# Building RetGui

## Video on desktop

On Windows, Linux, and macOS, Cargo uses `curl` and `tar` to download and unpack
the prebuilt static GStreamer SDK on the first build with the `video` feature.
It caches the SDK in the Cargo target directory. Prebuilt applications already
contain the GStreamer libraries.

The Linux SDK requests `-lnsl` at link time. On Pop!_OS, Ubuntu, and Debian,
install the `libnsl` development package before building with `video` (enabled
by default in the gallery).

```sh
sudo apt install libnsl-dev
```

### Offline builds

Set `RETGUI_GSTREAMER_SDK` to the directory containing the GStreamer SDK archive
for your target and the pkgconf archive for your build host. Use this option to
build with locally prepared archives before the corresponding SDK release is published.

### Publishing the SDK

The [Prebuild static GStreamer SDK workflow](.github/workflows/gstreamer-sdk.yml)
builds and tests the archives and can publish them as GitHub Release assets.
The release tag is recorded in [sdk-version](retgui/build-support/sdk-version).
Publish that release before shipping a RetGui version that references it.
