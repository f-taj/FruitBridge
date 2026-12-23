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
            "-fpsprobesize", "0",
            "-probesize", "32768",
            "-analyzeduration", "0",
            "-f", "h264",
            "-i", "pipe:0",
            "-an",
            // The in-game screen is wider than most phones. Like the Linux version, an
            // upright picture fills it. A landscape one keeps its shape.
            "-vf", "scale=w=576:h='if(gt(iw,ih),2*trunc(576*ih/iw/2),1024)',pad=576:1024:0:(oh-ih)/2:black,format=bgra",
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
