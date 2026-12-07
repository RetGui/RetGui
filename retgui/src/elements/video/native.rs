use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use std::ptr::NonNull;
use std::sync::OnceLock;

use image::RgbaImage;

use super::Playback;

type FrameCallback = unsafe extern "C" fn(*mut c_void, *const u8, c_int, c_int, c_int);

unsafe extern "C" {
    fn retgui_video_init() -> c_int;
    fn retgui_video_open(path: *const c_char) -> *mut c_void;
    fn retgui_video_close(video: *mut c_void);
    fn retgui_video_play(video: *mut c_void, playing: c_int);
    fn retgui_video_seek(video: *mut c_void, nanoseconds: i64);
    fn retgui_video_set_rate(video: *mut c_void, rate: f64, nanoseconds: i64) -> c_int;
    fn retgui_video_volume(video: *mut c_void, volume: f64);
    fn retgui_video_poll(
        video: *mut c_void,
        position: *mut f64,
        duration: *mut f64,
        playing: *mut c_int,
        pending: *mut c_int,
        frame_rate: *mut f64,
        frame: FrameCallback,
        user: *mut c_void,
    ) -> *const c_char;
}

pub(super) struct Player(NonNull<c_void>);

impl Player {
    pub fn open(path: &Path) -> Result<Self, String> {
        static INITIALIZED: OnceLock<bool> = OnceLock::new();
        // GStreamer's global initialization and static plugin registration run once.
        if !INITIALIZED.get_or_init(|| unsafe { retgui_video_init() != 0 }) {
            return Err("Could not initialize GStreamer".into());
        }
        let path = std::path::absolute(path).map_err(|error| error.to_string())?;
        #[cfg(unix)]
        let bytes = std::os::unix::ffi::OsStrExt::as_bytes(path.as_os_str());
        #[cfg(windows)]
        let bytes = path.to_str().ok_or("Video path must be valid UTF-8")?.as_bytes();
        let path = CString::new(bytes).map_err(|error| error.to_string())?;
        // The bridge takes its own copy of the URI and returns an owned player.
        NonNull::new(unsafe { retgui_video_open(path.as_ptr()) })
            .map(Self)
            .ok_or_else(|| "Could not open the GStreamer video pipeline".into())
    }

    pub fn play(&self, playing: bool) {
        unsafe { retgui_video_play(self.0.as_ptr(), playing.into()) }
    }

    pub fn seek(&self, seconds: f64) {
        unsafe { retgui_video_seek(self.0.as_ptr(), (seconds * 1_000_000_000.0) as i64) }
    }

    pub fn set_rate(&self, rate: f64, seconds: f64) -> bool {
        unsafe { retgui_video_set_rate(self.0.as_ptr(), rate, (seconds * 1_000_000_000.0) as i64) != 0 }
    }

    pub fn volume(&self, volume: f64) {
        unsafe { retgui_video_volume(self.0.as_ptr(), volume) }
    }

    pub fn poll(&mut self) -> Result<Playback, String> {
        let mut state = Playback::default();
        let mut playing = 0;
        let mut pending = 0;
        let mut frame_rate = 0.0;
        // The bridge calls copy_frame synchronously while the mapped frame is valid.
        let error = unsafe {
            retgui_video_poll(
                self.0.as_ptr(),
                &mut state.position,
                &mut state.duration,
                &mut playing,
                &mut pending,
                &mut frame_rate,
                copy_frame,
                (&raw mut state.frame).cast(),
            )
        };
        if !error.is_null() {
            return Err(unsafe { CStr::from_ptr(error) }.to_string_lossy().into_owned());
        }
        state.playing = playing != 0;
        state.pending = pending != 0;
        state.frame_rate = (frame_rate > 0.0).then_some(frame_rate);
        Ok(state)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        unsafe { retgui_video_close(self.0.as_ptr()) }
    }
}

unsafe extern "C" fn copy_frame(user: *mut c_void, data: *const u8, width: c_int, height: c_int, stride: c_int) {
    if data.is_null() || width <= 0 || height <= 0 || width > u16::MAX.into() || height > u16::MAX.into() {
        return;
    }
    let row_bytes = width as usize * 4;
    if (stride.unsigned_abs() as usize) < row_bytes {
        return;
    }
    let Some(size) = row_bytes.checked_mul(height as usize) else {
        return;
    };
    let mut pixels = Vec::new();
    if pixels.try_reserve_exact(size).is_err() {
        return;
    }
    for row in 0..height {
        // GStreamer owns this mapping, including the logical top row when stride is negative.
        let source = unsafe { data.offset(row as isize * stride as isize) };
        pixels.extend_from_slice(unsafe { std::slice::from_raw_parts(source, row_bytes) });
    }
    unsafe { *user.cast::<Option<RgbaImage>>() = RgbaImage::from_raw(width as u32, height as u32, pixels) };
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::{Duration, Instant};

    use super::Player;
    use crate::elements::video::Playback;

    #[test]
    fn static_gstreamer_prerolls_and_seeks_mp4() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/assets/video-smoke.mp4");
        let mut player = Player::open(&path).unwrap();
        let first = wait_for(&mut player, |state| state.frame.is_some() && state.duration > 0.9);
        assert_eq!(first.frame.unwrap().dimensions(), (64, 48));

        player.seek(0.6);
        let seek = wait_for(&mut player, |state| state.frame.is_some() && state.position > 0.5);
        assert_eq!(seek.frame.unwrap().dimensions(), (64, 48));

        player.play(true);
        wait_for(&mut player, |state| state.playing && state.position > 0.65);
        player.play(false);
        wait_for(&mut player, |state| !state.playing);
    }

    fn wait_for(player: &mut Player, ready: impl Fn(&Playback) -> bool) -> Playback {
        let timeout = Instant::now() + Duration::from_secs(10);
        loop {
            let state = player.poll().unwrap();
            if ready(&state) {
                return state;
            }
            assert!(
                Instant::now() < timeout,
                "The GStreamer pipeline did not reach the requested playback state"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
