//! Logging to stdout and to `prism.log` in the app's log folder.

use std::fs::File;
use std::io::{self, Write};
use std::sync::Mutex;

use tracing::Subscriber;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::writer::MakeWriter;
use tracing_subscriber::util::SubscriberInitExt;

/// Starts logging first thing in `run()`. If the log file can't be opened,
/// stdout is enough.
pub fn start() {
    let file =
        crate::startup::resolve_log_path().and_then(|path| crate::startup::open_log_file(&path));
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));
    let _ = build(filter, Output::new(file)).try_init();
}

fn build(filter: EnvFilter, output: Output) -> impl Subscriber + Send + Sync + 'static {
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_writer(output)
        .finish()
}

struct Output {
    file: Option<Mutex<File>>,
}

impl Output {
    fn new(file: Option<File>) -> Self {
        Self {
            file: file.map(Mutex::new),
        }
    }
}

struct OutputWriter<'a> {
    file: Option<&'a Mutex<File>>,
}

impl<'a> MakeWriter<'a> for Output {
    type Writer = OutputWriter<'a>;

    fn make_writer(&'a self) -> Self::Writer {
        OutputWriter {
            file: self.file.as_ref(),
        }
    }
}

impl Write for OutputWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let stdout = io::stdout();
        stdout.lock().write_all(buf)?;
        if let Some(file) = self.file {
            let mut file = file.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let _ = file.write_all(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let stdout = io::stdout();
        let _ = stdout.lock().flush();
        if let Some(file) = self.file {
            let mut file = file.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let _ = file.flush();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use tracing::subscriber::with_default;

    use super::*;

    fn temp_log(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "prism-logging-{name}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("prism.log")
    }

    #[test]
    fn the_file_gets_the_same_level_and_no_colour_codes() {
        let path = temp_log("plain");
        let file = File::create(&path).unwrap();
        let subscriber = build(EnvFilter::new("warn"), Output::new(Some(file)));

        with_default(subscriber, || {
            tracing::info!("below the level");
            tracing::warn!(answer = 42, "written to both");
        });

        let written = std::fs::read(&path).unwrap();
        let text = String::from_utf8(written.clone()).unwrap();
        assert!(text.contains("written to both"));
        assert!(!text.contains("below the level"));
        assert!(!written.contains(&0x1b), "the file contains an escape code");
        assert_eq!(text.matches("written to both").count(), 1);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
