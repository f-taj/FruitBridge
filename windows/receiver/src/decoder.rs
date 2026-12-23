use std::io;
use std::process::{Child, Command, Stdio};
use std::os::windows::process::CommandExt;

pub fn start() -> io::Result<Child> {
    let bundled = std::env::current_exe()?.with_file_name("ffmpeg.exe");
    let executable = if bundled.is_file() { bundled } else { "ffmpeg".into() };
    Command::new(executable)
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .args([
            "-hide_banner",
            "-loglevel", "warning",
            "-nostdin",
            "-flags", "low_delay",
            "-threads", "1",
            "-probesize", "32768",
            "-analyzeduration", "100000",
            "-f", "h264",
            "-i", "pipe:0",
            "-an",
            "-vf", "scale=464:1024:force_original_aspect_ratio=decrease,pad=464:1024:(ow-iw)/2:(oh-ih)/2,format=bgra",
            "-fps_mode", "passthrough",
            "-c:v", "rawvideo",
            "-threads:v", "1",
            "-pix_fmt", "bgra",
            "-flush_packets", "1",
            "-f", "rawvideo",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
}
