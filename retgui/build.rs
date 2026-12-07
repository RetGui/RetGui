fn main() {
    #[cfg(feature = "video")]
    static_gstreamer::build();
}

#[cfg(feature = "video")]
mod static_gstreamer {
    use std::env;
    use std::fs::{self, File};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const VCPKG_REVISION: &str = "085a2c3559229d0f0828d8eabc5d8acecefef2ba";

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
            unsupported => panic!("Unsupported host for the static GStreamer build: {unsupported}"),
        };

        println!("cargo:rerun-if-changed=src/elements/video/gstreamer.c");
        println!("cargo:rerun-if-changed=build-support/pixi.toml");
        println!("cargo:rerun-if-changed=build-support/pixi.lock");
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let target_dir = out
            .ancestors()
            .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
            .and_then(|dir| dir.parent()?.parent())
            .unwrap_or(&out);
        let root = target_dir.join("gstreamer-vcpkg");
        let installed = prepare_sdk(&root, host, triplet, audio);
        link(&installed, host, triplet, audio);
    }

    fn run(command: &mut Command) {
        let status = command
            .status()
            .unwrap_or_else(|error| panic!("Running {command:?}: {error}"));
        assert!(status.success(), "{command:?} failed with {status}");
    }

    fn prepare_sdk(root: &Path, host: &str, triplet: &str, audio: &str) -> PathBuf {
        fs::create_dir_all(root).unwrap();
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("retgui.lock"))
            .unwrap();
        lock.lock().unwrap();

        let source = root;
        let system_path = env::var_os("PATH").unwrap_or_default();
        let tools = if cfg!(windows) {
            None
        } else {
            Some(prepare_unix_tools(root, host))
        };
        let path = env::join_paths(tools.into_iter().chain(env::split_paths(&system_path))).unwrap();
        let checkout = Command::new("git")
            .current_dir(source)
            .args(["rev-parse", "HEAD"])
            .output();
        if !checkout.is_ok_and(|output| {
            output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == VCPKG_REVISION
        }) {
            run(Command::new("git").current_dir(source).args(["init", "-q"]));
            run(Command::new("git").current_dir(source).args([
                "fetch",
                "--depth=1",
                "https://github.com/microsoft/vcpkg",
                VCPKG_REVISION,
            ]));
            run(Command::new("git")
                .current_dir(source)
                .args(["checkout", "-q", "--detach", "FETCH_HEAD"]));
        }

        let exe = source.join(if cfg!(windows) { "vcpkg.exe" } else { "vcpkg" });
        if !exe.is_file() {
            let mut bootstrap = if cfg!(windows) {
                let mut command = Command::new("cmd");
                command.args(["/C", "bootstrap-vcpkg.bat"]);
                command
            } else {
                Command::new("./bootstrap-vcpkg.sh")
            };
            run(bootstrap.current_dir(source).env("PATH", &path).arg("-disableMetrics"));
        }

        let features = if audio == "alsa" { ",alsa" } else { "" };
        run(Command::new(exe)
            .current_dir(source)
            .env("PATH", path)
            .env("VCPKG_DISABLE_METRICS", "1")
            .env_remove("PKG_CONFIG_PATH")
            .env_remove("PKG_CONFIG_LIBDIR")
            .env_remove("PKG_CONFIG_SYSROOT_DIR")
            .args([
                "install",
                &format!("gstreamer[core,plugins-base,plugins-good,libav{features}]:{triplet}"),
                &format!("pkgconf:{host}"),
                "--host-triplet",
                host,
            ]));
        source.join("installed")
    }

    fn prepare_unix_tools(root: &Path, host: &str) -> PathBuf {
        const PIXI_VERSION: &str = "0.65.0";
        let (platform, sha256) = match host {
            "x64-linux" => (
                "x86_64-unknown-linux-musl",
                "216adf73a7ba92547d38a4768c2c7cdad8cabb90af466b00c9ef69db89dc8649",
            ),
            "arm64-linux" => (
                "aarch64-unknown-linux-musl",
                "c77be0963888a2da84dc79f331bfef7feee9945aff2b2e6ae555e72c4172258f",
            ),
            "x64-osx" => (
                "x86_64-apple-darwin",
                "e87394f3ae00023655a63f8b7b4eae541410c342756d52ffaef65eebeb4e27f1",
            ),
            "arm64-osx" => (
                "aarch64-apple-darwin",
                "9a64317d9f63381de1b873f172048b5c5cb591fec520bfa384ca8e25357ca47b",
            ),
            _ => unreachable!(),
        };

        let tools = root.join("host-tools");
        fs::create_dir_all(&tools).unwrap();
        let pixi = tools.join(format!("pixi-{PIXI_VERSION}"));
        if !pixi.is_file() {
            let name = format!("pixi-{platform}.tar.gz");
            let archive = tools.join(&name);
            let url = format!("https://github.com/prefix-dev/pixi/releases/download/v{PIXI_VERSION}/{name}");
            run(Command::new("curl")
                .args(["--fail", "--silent", "--show-error", "--location", "--retry", "3"])
                .arg("--output")
                .arg(&archive)
                .arg(url));
            let mut checksum = if cfg!(target_os = "macos") {
                let mut command = Command::new("shasum");
                command.args(["-a", "256"]);
                command
            } else {
                Command::new("sha256sum")
            };
            let computed = checksum
                .arg(&archive)
                .output()
                .expect("Could not hash the Pixi download");
            assert!(
                computed.status.success()
                    && String::from_utf8_lossy(&computed.stdout).split_whitespace().next() == Some(sha256),
                "The Pixi download failed checksum verification"
            );
            run(Command::new("tar")
                .current_dir(&tools)
                .arg("-xzf")
                .arg(&archive)
                .arg("pixi"));
            fs::rename(tools.join("pixi"), &pixi).unwrap();
        }
        fs::write(tools.join("pixi.toml"), include_bytes!("build-support/pixi.toml")).unwrap();
        fs::write(tools.join("pixi.lock"), include_bytes!("build-support/pixi.lock")).unwrap();
        run(Command::new(pixi).current_dir(&tools).args(["install", "--locked"]));
        tools.join(".pixi/envs/default/bin")
    }

    fn link(installed: &Path, host: &str, triplet: &str, audio: &str) {
        let prefix = installed.join(triplet);
        let pkgconf =
            installed
                .join(host)
                .join("tools/pkgconf")
                .join(if cfg!(windows) { "pkgconf.exe" } else { "pkgconf" });
        let pkgdirs = env::join_paths([prefix.join("lib/pkgconfig"), prefix.join("share/pkgconfig")]).unwrap();
        // A build script is a separate process and these settings apply only to its
        // pkg-config invocations. The private SDK takes precedence over any system SDK.
        unsafe {
            env::set_var("PKG_CONFIG", &pkgconf);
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
        bridge.compile("retgui_video_gstreamer");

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
