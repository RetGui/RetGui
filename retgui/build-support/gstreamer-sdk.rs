use std::env;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

const VCPKG_REVISION: &str = "085a2c3559229d0f0828d8eabc5d8acecefef2ba";

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let [root, host, triplet, output] = args.as_slice() else {
        panic!("Usage: gstreamer-sdk <vcpkg root> <host triplet> <target triplet> <output directory>");
    };
    let audio = if triplet.ends_with("-linux") { "alsa" } else { "" };
    fs::create_dir_all(root).unwrap();
    let root = fs::canonicalize(root).unwrap();
    let installed = prepare_sdk(&root, host, triplet, audio);
    let output = Path::new(output);
    fs::create_dir_all(output).unwrap();
    let output = output.canonicalize().unwrap();
    let tar = if cfg!(windows) { "tar.exe" } else { "tar" };
    run(Command::new(tar)
        .arg("-czf")
        .arg(output.join(format!("gstreamer-{triplet}.tar.gz")))
        .arg("-C")
        .arg(installed.join(triplet))
        .args(["include", "lib", "share"]));
    run(Command::new(tar)
        .arg("-czf")
        .arg(output.join(format!("pkgconf-{host}.tar.gz")))
        .arg("-C")
        .arg(installed.join(host).join("tools/pkgconf"))
        .arg("."));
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
    if !checkout
        .is_ok_and(|output| output.status.success() && String::from_utf8_lossy(&output.stdout).trim() == VCPKG_REVISION)
    {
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
    fs::write(tools.join("pixi.toml"), include_bytes!("pixi.toml")).unwrap();
    fs::write(tools.join("pixi.lock"), include_bytes!("pixi.lock")).unwrap();
    run(Command::new(pixi).current_dir(&tools).args(["install", "--locked"]));
    tools.join(".pixi/envs/default/bin")
}
