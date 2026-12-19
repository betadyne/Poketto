use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use log::{Level, LevelFilter, Log, Metadata, Record};
use parking_lot::Mutex;

use crate::error::AppResult;

pub const DEFAULT_MAX_LOG_BYTES: u64 = 5 * 1024 * 1024;

pub fn format_log_line(
    timestamp: DateTime<Local>,
    target: &str,
    level: Level,
    message: &str,
) -> String {
    format!(
        "[{}][{}][{}][{}] {}",
        timestamp.format("%Y-%m-%d"),
        timestamp.format("%H:%M:%S"),
        target,
        level,
        message
    )
}

pub fn rotated_log_path(log_path: &Path) -> PathBuf {
    let mut os = log_path.as_os_str().to_os_string();
    os.push(".1");
    PathBuf::from(os)
}

pub struct RotatingFileWriter {
    path: PathBuf,
    max_bytes: u64,
    lock: Mutex<()>,
}

impl RotatingFileWriter {
    pub fn new(path: PathBuf, max_bytes: u64) -> Self {
        Self {
            path,
            max_bytes,
            lock: Mutex::new(()),
        }
    }

    pub fn write_line(&self, line: &str) -> AppResult<()> {
        let _guard = self.lock.lock();
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let incoming = (line.len() as u64).saturating_add(1);
        let current_len = fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        if current_len > 0 && current_len.saturating_add(incoming) > self.max_bytes {
            let backup = rotated_log_path(&self.path);
            if backup.exists() {
                fs::remove_file(&backup)?;
            }
            fs::rename(&self.path, &backup)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{line}")?;
        Ok(())
    }
}

pub struct FileLogger {
    writer: RotatingFileWriter,
    level: LevelFilter,
}

impl FileLogger {
    pub fn new(path: PathBuf, max_bytes: u64, level: LevelFilter) -> Self {
        Self {
            writer: RotatingFileWriter::new(path, max_bytes),
            level,
        }
    }
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let message = record.args().to_string();
        let line = format_log_line(Local::now(), record.target(), record.level(), &message);
        let _ = self.writer.write_line(&line);
    }

    fn flush(&self) {}
}

pub fn init_file_logger(log_path: PathBuf) -> AppResult<()> {
    init_file_logger_with_max_bytes(log_path, DEFAULT_MAX_LOG_BYTES, LevelFilter::Info)
}

pub fn init_file_logger_with_max_bytes(
    log_path: PathBuf,
    max_bytes: u64,
    level: LevelFilter,
) -> AppResult<()> {
    if let Some(parent) = log_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let logger = FileLogger::new(log_path, max_bytes, level);
    if log::set_boxed_logger(Box::new(logger)).is_ok() {
        log::set_max_level(level);
    }
    Ok(())
}

pub fn read_log_file_at(log_path: &Path, limit: Option<usize>) -> AppResult<Vec<String>> {
    if !log_path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(log_path)?;
    let lines: Vec<String> = content.lines().map(String::from).collect();
    match limit {
        Some(n) if n < lines.len() => Ok(lines[lines.len() - n..].to_vec()),
        _ => Ok(lines),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use std::fs;

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "poketto-log-{prefix}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn test_format_log_line_matches_logs_view_contract() {
        let ts = Local
            .with_ymd_and_hms(2026, 12, 19, 10, 30, 45)
            .single()
            .expect("valid local datetime");
        let line = format_log_line(ts, "poketto_core::database", Level::Info, "Loaded 4 games");
        assert_eq!(
            line,
            "[2026-12-19][10:30:45][poketto_core::database][INFO] Loaded 4 games"
        );
    }

    #[test]
    fn test_rotated_log_path_appends_dot_one() {
        let path = Path::new("/tmp/Poketto/logs/Poketto.log");
        assert_eq!(
            rotated_log_path(path),
            PathBuf::from("/tmp/Poketto/logs/Poketto.log.1")
        );
    }

    #[test]
    fn test_writer_rotates_when_exceeding_max_bytes_and_replaces_old_backup() {
        let dir = unique_temp_dir("rotate");
        let log_path = dir.join("logs").join("Poketto.log");
        let backup_path = rotated_log_path(&log_path);
        let writer = RotatingFileWriter::new(log_path.clone(), 40);

        let line1 = "1234567890123456789012345";
        let line2 = "abcdefghijklmnopqrstuvwxy";
        let line3 = "zzzzzzzzzzzzzzzzzzzzzzzzz";

        writer.write_line(line1).expect("write first");
        assert!(!backup_path.exists());
        assert_eq!(read_log_file_at(&log_path, None).unwrap(), vec![line1]);

        writer
            .write_line(line2)
            .expect("write triggers first rotation");
        assert!(backup_path.exists());
        assert_eq!(read_log_file_at(&backup_path, None).unwrap(), vec![line1]);
        assert_eq!(read_log_file_at(&log_path, None).unwrap(), vec![line2]);

        writer
            .write_line(line3)
            .expect("write triggers second rotation");
        assert_eq!(read_log_file_at(&backup_path, None).unwrap(), vec![line2]);
        assert_eq!(read_log_file_at(&log_path, None).unwrap(), vec![line3]);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_read_log_file_at_handles_missing_and_tail_limits() {
        let dir = unique_temp_dir("reader");
        let log_path = dir.join("Poketto.log");

        assert!(read_log_file_at(&log_path, None).unwrap().is_empty());

        let writer = RotatingFileWriter::new(log_path.clone(), DEFAULT_MAX_LOG_BYTES);
        for idx in 1..=5 {
            writer.write_line(&format!("line-{idx}")).unwrap();
        }

        assert_eq!(
            read_log_file_at(&log_path, None).unwrap(),
            vec!["line-1", "line-2", "line-3", "line-4", "line-5"]
        );
        assert_eq!(
            read_log_file_at(&log_path, Some(2)).unwrap(),
            vec!["line-4", "line-5"]
        );
        assert_eq!(
            read_log_file_at(&log_path, Some(10)).unwrap(),
            vec!["line-1", "line-2", "line-3", "line-4", "line-5"]
        );
        assert!(read_log_file_at(&log_path, Some(0)).unwrap().is_empty());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_file_logger_filters_levels_and_writes_formatted_records() {
        let dir = unique_temp_dir("logger");
        let log_path = dir.join("Poketto.log");
        let logger = FileLogger::new(log_path.clone(), DEFAULT_MAX_LOG_BYTES, LevelFilter::Info);

        let debug_meta = Metadata::builder()
            .level(Level::Debug)
            .target("poketto_core")
            .build();
        let debug_record = Record::builder()
            .metadata(debug_meta)
            .args(format_args!("hidden debug"))
            .build();
        logger.log(&debug_record);

        let warn_meta = Metadata::builder()
            .level(Level::Warn)
            .target("poketto_core::test")
            .build();
        let warn_record = Record::builder()
            .metadata(warn_meta)
            .args(format_args!("visible warning"))
            .build();
        logger.log(&warn_record);

        let lines = read_log_file_at(&log_path, None).unwrap();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("[poketto_core::test][WARN] visible warning"));

        fs::remove_dir_all(&dir).ok();
    }
}
