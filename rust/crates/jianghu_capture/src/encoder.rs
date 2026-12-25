//! One FFmpeg child at a time. A single pipe worker gives writes a deadline
//! without copying or queuing an unbounded number of readback buffers.
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const WRITE_LIMIT: Duration = Duration::from_secs(20);
const DRAIN_LIMIT: Duration = Duration::from_secs(60);
const MUX_LIMIT: Duration = Duration::from_secs(120);
const REAP_LIMIT: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(15);

pub fn executable() -> Result<PathBuf, String> {
    media_tool("JIANGHU_FFPROBE", "ffprobe")?;
    media_tool("JIANGHU_FFMPEG", "ffmpeg")
}

fn media_tool(key: &str, name: &str) -> Result<PathBuf, String> {
    let path = std::env::var_os(key).map(PathBuf::from);
    #[cfg(windows)]
    {
        let path =
            path.ok_or_else(|| format!("start capture through tools/bevy_dev.ps1 or set {key}"))?;
        use std::path::{Component, Prefix};
        if !path.is_absolute()
            || !matches!(path.components().next(), Some(Component::Prefix(prefix))
                if matches!(prefix.kind(), Prefix::Disk(b'E' | b'H')) )
            || !path.is_file()
        {
            return Err(format!("{key} must identify a {name} executable on E or H"));
        }
        Ok(path)
    }
    #[cfg(not(windows))]
    Ok(path.unwrap_or_else(|| name.into()))
}

fn ffmpeg(exe: &Path) -> Command {
    let mut cmd = Command::new(exe);
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-nostats",
        "-xerror",
        "-filter_threads",
        "1",
        "-filter_complex_threads",
        "1",
        "-n",
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::inherit());
    cmd
}

/// The outer Windows job contains the complete tree. This guard also reaps
/// the individual encoder promptly on readback failure, early return or unwind.
struct OwnedChild(Child);

impl OwnedChild {
    fn wait(&mut self, stage: &str, limit: Duration) -> Result<(), String> {
        let result = poll_exit(&mut self.0, limit)
            .map_err(|e| format!("{stage} wait: {e}"))?
            .ok_or_else(|| format!("{stage} timed out after {limit:?}"))?;
        if !result.success() {
            return Err(format!("{stage} failed with {result}"));
        }
        Ok(())
    }
}

fn poll_exit(child: &mut Child, limit: Duration) -> io::Result<Option<ExitStatus>> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        let remaining = limit.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            return Ok(None);
        }
        thread::sleep(POLL.min(remaining));
    }
}

impl Drop for OwnedChild {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            if !matches!(poll_exit(&mut self.0, REAP_LIMIT), Ok(Some(_))) {
                eprintln!("[capture] failed to reap process {}", self.0.id());
            }
        }
    }
}

type Packet = (Vec<u8>, SyncSender<io::Result<()>>);

struct Pipe {
    sender: Option<SyncSender<Packet>>,
    worker: Option<JoinHandle<()>>,
}

impl Pipe {
    fn new(mut stream: impl Write + Send + 'static) -> Result<Self, String> {
        let (sender, receiver) = sync_channel::<Packet>(1);
        let worker = thread::Builder::new()
            .name("capture-pipe".into())
            .spawn(move || {
                for (data, reply) in receiver {
                    let result = stream.write_all(&data);
                    let failed = result.is_err();
                    drop(data);
                    if reply.try_send(result).is_err() || failed {
                        break;
                    }
                }
            })
            .map_err(|e| format!("capture writer: {e}"))?;
        Ok(Self {
            sender: Some(sender),
            worker: Some(worker),
        })
    }

    fn write(&self, data: Vec<u8>, limit: Duration) -> Result<(), String> {
        let (reply, ack) = sync_channel(1);
        self.sender
            .as_ref()
            .ok_or("encoder pipe closed")?
            .try_send((data, reply))
            .map_err(|_| "encoder queue full or closed")?;
        ack.recv_timeout(limit)
            .map_err(|e| format!("encoder write acknowledgement: {e}"))?
            .map_err(|e| format!("encoder write: {e}"))
    }

    fn close(&mut self) -> Result<(), String> {
        self.sender.take();
        let Some(worker) = self.worker.take() else {
            return Ok(());
        };
        let start = Instant::now();
        while !worker.is_finished() {
            if start.elapsed() >= REAP_LIMIT {
                return Err("encoder writer did not stop".into());
            }
            thread::sleep(POLL);
        }
        worker.join().map_err(|_| "encoder writer panicked".into())
    }
}

impl Drop for Pipe {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            eprintln!("[capture] {error}");
        }
    }
}

#[derive(Clone, Copy)]
struct StreamSpec {
    width: u32,
    height: u32,
    fps: u32,
}

impl StreamSpec {
    fn validate(self, json: &str, expected: u32) -> Result<(), String> {
        let info: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("probe JSON: {e}"))?;
        let streams = info["streams"].as_array().ok_or("missing streams")?;
        let video = streams
            .iter()
            .find(|s| s["codec_type"] == "video")
            .ok_or("missing video")?;
        let audio = streams
            .iter()
            .find(|s| s["codec_type"] == "audio")
            .ok_or("missing audio")?;
        let duration = audio["duration"]
            .as_str()
            .and_then(|s| s.parse::<f64>().ok());
        let expected_secs = f64::from(expected) / f64::from(self.fps);
        // Allow one video frame or two 1024-sample AAC packets of padding.
        let tolerance = (1.0 / f64::from(self.fps)).max(2048.0 / 48_000.0);
        if streams.len() != 2
            || video["codec_name"] != "h264"
            || video["width"] != self.width
            || video["height"] != self.height
            || video["avg_frame_rate"] != format!("{}/1", self.fps)
            || video["nb_frames"]
                .as_str()
                .and_then(|s| s.parse::<u32>().ok())
                != Some(expected)
            || audio["codec_name"] != "aac"
            || audio["sample_rate"] != "48000"
            || audio["channels"] != 2
            || !duration.is_some_and(|t| t > 0.0 && (t - expected_secs).abs() <= tolerance)
        {
            return Err(format!("unexpected audio or video metadata: {info}"));
        }
        Ok(())
    }
}

// No fixed shared video_only.mp4 and no destructive retry. A failed run can
// only remove the known files inside its own exclusively created directory.
struct Staging(PathBuf);

impl Staging {
    fn create(destination: &Path) -> Result<Self, String> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let tag = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir =
            destination.with_file_name(format!(".jianghu-capture-{}-{tag}", std::process::id()));
        fs::create_dir(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        Ok(Self(dir))
    }

    fn silent(&self) -> PathBuf {
        self.0.join("video.mp4")
    }
    fn muxed(&self) -> PathBuf {
        self.0.join("muxed.mp4")
    }
    fn progress(&self) -> PathBuf {
        self.0.join("progress.txt")
    }

    fn metadata(&self) -> PathBuf {
        self.0.join("streams.json")
    }

    fn verify_streams(&self, spec: StreamSpec, expected: u32) -> Result<(), String> {
        let json = fs::File::create_new(self.metadata()).map_err(|e| format!("probe file: {e}"))?;
        let mut probe = OwnedChild(Command::new(media_tool("JIANGHU_FFPROBE", "ffprobe")?)
            .args(["-v", "error", "-threads", "1", "-show_entries",
                "stream=codec_type,codec_name,width,height,avg_frame_rate,nb_frames,duration,sample_rate,channels",
                "-of", "json", "-i"])
            .arg(self.muxed())
            .stdin(Stdio::null())
            .stdout(json)
            .stderr(Stdio::inherit())
            .spawn().map_err(|e| format!("spawn stream probe: {e}"))?);
        probe.wait("stream probe", Duration::from_secs(20))?;
        let mut streams = String::new();
        fs::File::open(self.metadata())
            .and_then(|f| f.take(64 * 1024).read_to_string(&mut streams))
            .map_err(|e| format!("read stream probe: {e}"))?;
        spec.validate(&streams, expected)
    }

    fn publish(&self, output: &Path, expected: u32) -> Result<(), String> {
        let mut progress = String::new();
        fs::File::open(self.progress())
            .and_then(|f| f.take(1024 * 1024).read_to_string(&mut progress))
            .map_err(|e| format!("read mux progress: {e}"))?;
        let count = progress
            .lines()
            .rev()
            .find_map(|line| line.strip_prefix("frame="))
            .and_then(|n| n.trim().parse::<u32>().ok());
        if expected == 0
            || count != Some(expected)
            || progress.lines().last() != Some("progress=end")
            || !fs::metadata(self.muxed()).is_ok_and(|m| m.is_file() && m.len() > 0)
        {
            return Err(format!(
                "incomplete mux, expected {expected} frames, got {count:?}"
            ));
        }
        fs::rename(self.muxed(), output).map_err(|e| format!("publish {}: {e}", output.display()))
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        for file in [
            self.silent(),
            self.muxed(),
            self.progress(),
            self.metadata(),
        ] {
            if let Err(e) = fs::remove_file(&file)
                && e.kind() != io::ErrorKind::NotFound
            {
                eprintln!("[capture] cleanup {}: {e}", file.display());
            }
        }
        if let Err(e) = fs::remove_dir(&self.0) {
            eprintln!("[capture] cleanup {}: {e}", self.0.display());
        }
    }
}

pub struct Encoder {
    // Drop order matters on errors. Killing the reader releases a blocked pipe.
    child: OwnedChild,
    pipe: Pipe,
    stage: Staging,
    exe: PathBuf,
    output: PathBuf,
    spec: StreamSpec,
    written: u32,
}

impl Encoder {
    pub fn start(
        exe: &Path,
        output: &Path,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<Self, String> {
        let stage = Staging::create(output)?;
        let mut child = OwnedChild(
            ffmpeg(exe)
                .args([
                    "-threads",
                    "1",
                    "-f",
                    "rawvideo",
                    "-pixel_format",
                    "rgba",
                    "-video_size",
                ])
                .arg(format!("{width}x{height}"))
                .args([
                    "-framerate",
                    &fps.to_string(),
                    "-i",
                    "pipe:0",
                    "-an",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "fast",
                    "-crf",
                    "15",
                    "-threads",
                    "1",
                    "-pix_fmt",
                    "yuv420p",
                    "-movflags",
                    "+faststart",
                ])
                .arg(stage.silent())
                .stdin(Stdio::piped())
                .spawn()
                .map_err(|e| format!("spawn encoder: {e}"))?,
        );
        let pipe = Pipe::new(child.0.stdin.take().ok_or("missing encoder pipe")?)?;
        Ok(Self {
            child,
            pipe,
            stage,
            exe: exe.to_owned(),
            output: output.to_owned(),
            spec: StreamSpec { width, height, fps },
            written: 0,
        })
    }

    pub fn write(&mut self, data: Vec<u8>) -> Result<(), String> {
        if data.len() != self.spec.width as usize * self.spec.height as usize * 4 {
            return Err(format!("bad RGBA frame length {}", data.len()));
        }
        self.pipe.write(data, WRITE_LIMIT)?;
        self.written += 1;
        Ok(())
    }

    pub fn finish(
        mut self,
        expected: u32,
        wav: &Path,
        write_audio: impl FnOnce(&Path) -> Result<usize, String>,
    ) -> Result<usize, String> {
        if expected == 0 || self.written != expected {
            return Err(format!(
                "expected {expected} frames, wrote {}",
                self.written
            ));
        }
        self.pipe.close()?;
        self.child.wait("video encoder", DRAIN_LIMIT)?;
        // Avoid overlapping the encoder's working set with the stereo mix.
        let cues = write_audio(wav)?;
        let mut mux = OwnedChild(
            ffmpeg(&self.exe)
                .arg("-progress")
                .arg(self.stage.progress())
                .args(["-threads", "1", "-i"])
                .arg(self.stage.silent())
                .args(["-threads", "1", "-i"])
                .arg(wav)
                .args([
                    "-map",
                    "0:v:0",
                    "-map",
                    "1:a:0",
                    "-c:v",
                    "copy",
                    "-af",
                    "loudnorm=I=-14:TP=-1.5:LRA=11",
                    "-c:a",
                    "aac",
                    "-ar",
                    "48000",
                    "-b:a",
                    "320k",
                    "-threads",
                    "1",
                    "-shortest",
                    "-movflags",
                    "+faststart",
                ])
                .arg(self.stage.muxed())
                .spawn()
                .map_err(|e| format!("spawn audio mux: {e}"))?,
        );
        mux.wait("audio mux", MUX_LIMIT)?;
        self.stage.verify_streams(self.spec, expected)?;
        self.stage.publish(&self.output, expected)?;
        Ok(cues)
    }
}

/// Decodes both video and audio streams to null via FFmpeg for CaptureCheck integration tests.
pub fn verify_test_streams(output: &Path, progress: &Path, frames: u32) {
    let mut decode = OwnedChild(
        ffmpeg(&executable().unwrap())
            .arg("-progress")
            .arg(progress)
            .args(["-threads", "1", "-i"])
            .arg(output)
            .args([
                "-map", "0:v:0", "-map", "0:a:0", "-threads", "1", "-f", "null", "-",
            ])
            .spawn()
            .unwrap(),
    );
    decode
        .wait("decode both streams", Duration::from_secs(20))
        .unwrap();
    let log = fs::read_to_string(progress).unwrap();
    assert_eq!(log.lines().last(), Some("progress=end"));
    assert!(log.lines().any(|line| line == format!("frame={frames}")));
}

#[cfg(test)]
mod tests {
    use super::super::tests::Scratch;
    use super::*;

    #[test]
    fn stream_gate_catches_rate_duration_size_and_missing_tracks() {
        let spec = StreamSpec {
            width: 640,
            height: 360,
            fps: 30,
        };
        let valid = serde_json::json!({"streams":[
            {"codec_type":"video","codec_name":"h264","width":640,"height":360,
             "avg_frame_rate":"30/1","nb_frames":"900"},
            {"codec_type":"audio","codec_name":"aac","sample_rate":"48000",
             "channels":2,"duration":"29.995"}
        ]});
        spec.validate(&valid.to_string(), 900).unwrap();
        for (i, key, value) in [
            (0, "width", serde_json::json!(1280)),
            (0, "nb_frames", serde_json::json!("899")),
            (0, "avg_frame_rate", serde_json::json!("60/1")),
            (1, "duration", serde_json::json!("20.0")),
            (1, "channels", serde_json::json!(1)),
            (1, "sample_rate", serde_json::json!("96000")),
            (1, "codec_type", serde_json::json!("data")),
        ] {
            let mut broken = valid.clone();
            broken["streams"][i][key] = value;
            assert!(spec.validate(&broken.to_string(), 900).is_err(), "{key}");
        }
    }

    struct Blocked(std::sync::mpsc::Receiver<()>);

    impl Write for Blocked {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            let _ = self.0.recv_timeout(Duration::from_secs(2));
            Ok(data.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn pipe_has_a_deadline_and_a_bounded_shutdown() {
        let (release, gate) = sync_channel(1);
        let mut pipe = Pipe::new(Blocked(gate)).unwrap();
        let error = pipe.write(vec![1], Duration::from_millis(50)).unwrap_err();
        assert!(error.contains("acknowledgement"));
        release.send(()).unwrap();
        pipe.close().unwrap();
        assert!(pipe.worker.is_none());
        assert!(pipe.write(vec![1], Duration::ZERO).is_err());
    }

    #[test]
    fn publication_needs_a_complete_fresh_file_and_final_frame_count() {
        let scratch = Scratch::new();
        let output = scratch.output();
        fs::write(&output, b"good").unwrap();
        for (bytes, progress) in [
            ("", "frame=2\nprogress=end\n"),
            ("partial", "frame=1\nprogress=end\n"),
            ("partial", "frame=2\nprogress=continue\n"),
            (
                "partial",
                "frame=2\nprogress=continue\nframe=3\nprogress=end\n",
            ),
            (
                "partial",
                "frame=2\nprogress=continue\nframe=n/a\nprogress=end\n",
            ),
        ] {
            let stage = Staging::create(&output).unwrap();
            fs::write(stage.muxed(), bytes).unwrap();
            fs::write(stage.progress(), progress).unwrap();
            assert!(stage.publish(&output, 2).is_err());
            assert_eq!(fs::read(&output).unwrap(), b"good");
        }
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "Requires local FFmpeg. Run bevy_dev.ps1 -Action CaptureCheck"]
    fn audio_failure_and_failed_mux_preserve_the_previous_recording() {
        let scratch = Scratch::new();
        let output = scratch.output();
        let audio = scratch.0.join("audio.wav");
        fs::write(&output, b"good").unwrap();
        for corrupt in [false, true] {
            let mut encoder = Encoder::start(&executable().unwrap(), &output, 64, 36, 30).unwrap();
            encoder.write(vec![32; 64 * 36 * 4]).unwrap();
            let err = encoder
                .finish(1, &audio, |path| {
                    if !corrupt {
                        return Err("audio fixture failure".into());
                    }
                    fs::write(path, b"not a wave").unwrap();
                    Ok(0)
                })
                .unwrap_err();
            assert!(
                err.contains(if corrupt {
                    "audio mux failed"
                } else {
                    "audio fixture failure"
                }),
                "{err}"
            );
            assert_eq!(fs::read(&output).unwrap(), b"good");
        }
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 2);
    }

    #[test]
    #[ignore = "Requires local FFmpeg. Run bevy_dev.ps1 -Action CaptureCheck"]
    fn stalled_child_and_interrupted_encoding_leave_no_movie() {
        let scratch = Scratch::new();
        let output = scratch.output();
        let mut encoder = Encoder::start(&executable().unwrap(), &output, 64, 36, 30).unwrap();
        let err = encoder
            .child
            .wait("stalled", Duration::from_millis(100))
            .unwrap_err();
        assert!(err.contains("timed out"));
        drop(encoder);
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);
        let encoder = Encoder::start(&executable().unwrap(), &output, 64, 36, 30).unwrap();
        let err = encoder
            .finish(1, &scratch.0.join("audio.wav"), |_| {
                panic!("unexpected audio")
            })
            .unwrap_err();
        assert!(err.contains("wrote 0"));
        assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);
    }
}
