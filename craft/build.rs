fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(craft_gstreamer)");

    #[cfg(feature = "video")]
    static_gstreamer::build();
}

#[cfg(feature = "video")]
mod static_gstreamer {
    use std::env;
    use std::fs::{self, File};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const SDK_VERSION: &str = include_str!("build-support/sdk-version");

    pub fn build() {
        let target = env::var("TARGET").unwrap();
        let static_crt = env::var("CARGO_CFG_TARGET_FEATURE")
            .is_ok_and(|features| features.split(',').any(|feature| feature == "crt-static"));
        let (triplet, audio) = match target.as_str() {
            "x86_64-pc-windows-msvc" if static_crt => ("x64-windows-static", "directsound"),
            "x86_64-pc-windows-msvc" => ("x64-windows-static-md", "directsound"),
            "aarch64-pc-windows-msvc" if static_crt => ("arm64-windows-static", "directsound"),
            "aarch64-pc-windows-msvc" => ("arm64-windows-static-md", "directsound"),
            "x86_64-unknown-linux-gnu" => ("x64-linux", "alsa"),
            "aarch64-unknown-linux-gnu" => ("arm64-linux", "alsa"),
            "x86_64-apple-darwin" => ("x64-osx", "osxaudio"),
            "aarch64-apple-darwin" => ("arm64-osx", "osxaudio"),
            _ => return,
        };
        let host = match env::var("HOST").unwrap().as_str() {
            "x86_64-pc-windows-msvc" => "x64-windows",
            "aarch64-pc-windows-msvc" => "arm64-windows",
            "x86_64-unknown-linux-gnu" => "x64-linux",
            "aarch64-unknown-linux-gnu" => "arm64-linux",
            "x86_64-apple-darwin" => "x64-osx",
            "aarch64-apple-darwin" => "arm64-osx",
            unsupported => panic!("Unsupported host for the static GStreamer SDK: {unsupported}"),
        };

        println!("cargo:rerun-if-changed=src/elements/video/gstreamer.c");
        println!("cargo:rerun-if-changed=build-support/sdk-version");
        println!("cargo:rerun-if-env-changed=CRAFT_GSTREAMER_SDK");
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let target_dir = out
            .ancestors()
            .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
            .and_then(|dir| dir.parent()?.parent())
            .unwrap_or(&out);
        let version = SDK_VERSION.trim();
        let root = target_dir.join("gstreamer-sdk").join(version);
        let (prefix, pkgconf) = prepare_sdk(&root, version, host, triplet);
        link(&prefix, &pkgconf, triplet, audio);
        println!("cargo:rustc-cfg=craft_gstreamer");
    }

    fn prepare_sdk(root: &Path, version: &str, host: &str, triplet: &str) -> (PathBuf, PathBuf) {
        fs::create_dir_all(root).unwrap();
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("craft.lock"))
            .unwrap();
        lock.lock().unwrap();

        let prefix = unpack(root, version, &format!("gstreamer-{triplet}"));
        let tools = unpack(root, version, &format!("pkgconf-{host}"));
        let pkgconf = tools.join(if cfg!(windows) { "pkgconf.exe" } else { "pkgconf" });
        (prefix, pkgconf)
    }

    fn unpack(root: &Path, version: &str, name: &str) -> PathBuf {
        let destination = root.join(name);
        if destination.is_dir() {
            return destination;
        }

        let filename = format!("{name}.tar.gz");
        let staging = root.join(format!("{name}.partial"));
        if staging.exists() {
            fs::remove_dir_all(&staging).unwrap();
        }
        fs::create_dir(&staging).unwrap();
        let mut downloaded = None;
        let archive = if let Some(directory) = env::var_os("CRAFT_GSTREAMER_SDK") {
            PathBuf::from(directory).join(&filename)
        } else {
            let repository = env!("CARGO_PKG_REPOSITORY");
            let url = format!("{repository}/releases/download/{version}/{filename}");
            let path = root.join(&filename);
            let status = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" })
                .args([
                    "--fail",
                    "--silent",
                    "--show-error",
                    "--location",
                    "--retry",
                    "3",
                    "--proto",
                    "=https",
                ])
                .arg("--output")
                .arg(&path)
                .arg(&url)
                .status()
                .expect("Could not run curl to download the prebuilt GStreamer SDK");
            assert!(
                status.success(),
                "Could not download {url}. Publish the SDK release or set CRAFT_GSTREAMER_SDK to a directory containing {filename}."
            );
            downloaded = Some(path.clone());
            path
        };
        assert!(
            archive.is_file(),
            "Missing prebuilt GStreamer archive {}",
            archive.display()
        );
        run(Command::new(if cfg!(windows) { "tar.exe" } else { "tar" })
            .arg("-xzf")
            .arg(&archive)
            .arg("-C")
            .arg(&staging));
        fs::rename(staging, &destination).unwrap();
        if let Some(path) = downloaded {
            fs::remove_file(path).unwrap();
        }
        destination
    }

    fn run(command: &mut Command) {
        let status = command
            .status()
            .unwrap_or_else(|error| panic!("Running {command:?}: {error}"));
        assert!(status.success(), "{command:?} failed with {status}");
    }

    fn link(prefix: &Path, pkgconf: &Path, triplet: &str, audio: &str) {
        let pkgdirs = env::join_paths([prefix.join("lib/pkgconfig"), prefix.join("share/pkgconfig")]).unwrap();
        // A build script is a separate process and these settings apply only to its
        // pkg-config invocations. The private SDK takes precedence over any system SDK.
        unsafe {
            env::set_var("PKG_CONFIG", pkgconf);
            env::set_var("PKG_CONFIG_ALLOW_CROSS", "1");
            env::set_var("PKG_CONFIG_LIBDIR", &pkgdirs);
            env::remove_var("PKG_CONFIG_PATH");
            env::remove_var("PKG_CONFIG_SYSROOT_DIR");
        }
        let packages = format!(
            "gstapp gstautodetect gstplayback gstcoreelements gsttypefindfunctions gstisomp4 \
             gstlibav gstaudioconvert gstaudioresample gstvolume gstvideoconvertscale gst{audio}"
        );
        let package = pkg_config::Config::new()
            .cargo_metadata(false)
            .env_metadata(false)
            .arg("--dont-define-prefix")
            .statik(true)
            .probe(&packages)
            .unwrap_or_else(|error| panic!("Could not locate the private static GStreamer archives: {error}"));

        let mut bridge = cc::Build::new();
        bridge
            .file("src/elements/video/gstreamer.c")
            .includes(&package.include_paths);
        for (name, value) in &package.defines {
            bridge.define(name, value.as_deref());
        }
        bridge.compile("craft_video_gstreamer");

        for directory in &package.link_paths {
            println!("cargo:rustc-link-search=native={}", directory.display());
        }
        for directory in package.framework_paths {
            println!("cargo:rustc-link-search=framework={}", directory.display());
        }
        for framework in package.frameworks {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        for archive in package.link_files {
            let file = archive.file_name().unwrap().to_str().unwrap();
            let name = file
                .strip_suffix(".lib")
                .or_else(|| file.strip_prefix("lib").and_then(|file| file.strip_suffix(".a")))
                .unwrap_or_else(|| panic!("Expected a static archive, found {}", archive.display()));
            println!("cargo:rustc-link-search=native={}", archive.parent().unwrap().display());
            println!("cargo:rustc-link-lib=static:-bundle={name}");
        }
        for library in package.libs {
            if package.link_paths.iter().any(|path| {
                path.join(format!("lib{library}.a")).is_file() || path.join(format!("{library}.lib")).is_file()
            }) {
                println!("cargo:rustc-link-lib=static:-bundle={library}");
            } else {
                assert!(
                    !library.starts_with("gst")
                        && !matches!(
                            library.as_str(),
                            "avcodec" | "avfilter" | "avformat" | "avutil" | "swresample" | "swscale"
                        ),
                    "Missing static media library {library}"
                );
                println!("cargo:rustc-link-lib={library}");
            }
        }
        if triplet.contains("-windows") {
            // The static GLib pkg-config metadata omits these Win32 imports.
            println!("cargo:rustc-link-lib=advapi32");
            println!("cargo:rustc-link-lib=shell32");
        }
    }
}
