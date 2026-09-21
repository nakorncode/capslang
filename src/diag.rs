use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::GetCurrentProcessId;

const MAX_BYTES: usize = 256 * 1024;
const KEEP_BYTES: usize = 128 * 1024;

pub fn write(event: &str, fields: &[(&str, &str)]) {
    let line = format_line(
        &timestamp(),
        unsafe { GetCurrentProcessId() },
        crate::elevate::is_elevated(),
        env!("CARGO_PKG_VERSION"),
        event,
        fields,
    );
    let _ = append_line(&line);
}

pub fn format_line(
    timestamp: &str,
    pid: u32,
    elevated: bool,
    version: &str,
    event: &str,
    fields: &[(&str, &str)],
) -> String {
    let mut line = format!(
        "{timestamp} pid={pid} elevated={} v={version} {event}",
        if elevated { 1 } else { 0 }
    );
    for (key, value) in fields {
        line.push(' ');
        line.push_str(key);
        line.push('=');
        line.push_str(&sanitize(value));
    }
    line
}

pub fn capped_tail(contents: &[u8], max_bytes: usize, keep_bytes: usize) -> &[u8] {
    if contents.len() <= max_bytes {
        return contents;
    }
    let keep = keep_bytes.min(contents.len());
    let tail = &contents[contents.len() - keep..];
    match tail.iter().position(|&b| b == b'\n') {
        Some(i) => &tail[i + 1..],
        None => tail,
    }
}

fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect()
}

fn append_line(line: &str) -> std::io::Result<()> {
    let path = log_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Ok(existing) = fs::read(&path) {
        if existing.len() > MAX_BYTES {
            fs::write(&path, capped_tail(&existing, MAX_BYTES, KEEP_BYTES))?;
        }
    }
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(file, "{line}")?;
    file.flush()
}

fn log_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("CapsLang").join("capslang.log")
}

fn timestamp() -> String {
    let st = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond, st.wMilliseconds
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_line_is_one_space_separated_record() {
        assert_eq!(
            format_line(
                "2026-08-16T12:06:43.000",
                32308,
                false,
                "1.0.2",
                "start",
                &[("parent", "explorer.exe"), ("parent_pid", "34848")],
            ),
            "2026-08-16T12:06:43.000 pid=32308 elevated=0 v=1.0.2 start parent=explorer.exe parent_pid=34848"
        );
    }

    #[test]
    fn elevated_flag_is_one_when_elevated() {
        assert_eq!(
            format_line("t", 1, true, "1.0.2", "tray", &[("result", "ok")]),
            "t pid=1 elevated=1 v=1.0.2 tray result=ok"
        );
    }

    #[test]
    fn field_newlines_do_not_split_the_line() {
        let line = format_line(
            "t",
            1,
            false,
            "1.0.2",
            "tray",
            &[("error", "Failed to start\r\nicon")],
        );
        assert_eq!(
            line,
            "t pid=1 elevated=0 v=1.0.2 tray error=Failed_to_start__icon"
        );
        assert_eq!(line.lines().count(), 1);
    }

    #[test]
    fn oversize_log_keeps_the_tail_from_a_newline() {
        assert_eq!(capped_tail(b"xxxxOLD\nkeep\n", 10, 8), b"keep\n");
    }

    #[test]
    fn small_log_is_unchanged() {
        assert_eq!(capped_tail(b"short\n", 256, 128), b"short\n");
    }
}
