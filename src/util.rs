use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tokio::io::AsyncReadExt;
use tokio::process::Command;

pub async fn run_nu(
    nu_path: &str,
    pipeline: &str,
    cwd: &str,
    env: &HashMap<String, String>,
    timeout: Duration,
) -> anyhow::Result<(std::process::ExitStatus, String, String, u128)> {
    let start = Instant::now();
    let mut cmd = Command::new(nu_path);
    cmd.arg("-c").arg(pipeline).current_dir(cwd);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()?;

    let mut stdout = String::new();
    let mut stderr = String::new();

    let run = async {
        if let Some(mut out) = child.stdout.take() {
            let mut buf = Vec::new();
            out.read_to_end(&mut buf).await?;
            stdout = String::from_utf8_lossy(&buf).to_string();
        }
        if let Some(mut err) = child.stderr.take() {
            let mut buf = Vec::new();
            err.read_to_end(&mut buf).await?;
            stderr = String::from_utf8_lossy(&buf).to_string();
        }
        let status = child.wait().await?;
        Ok::<_, anyhow::Error>(status)
    };

    let status = tokio::time::timeout(timeout, run).await??;
    let took = start.elapsed().as_millis();
    Ok((
        status,
        truncate(&stdout, 200_000),
        truncate(&stderr, 50_000),
        took,
    ))
}

pub async fn run_binary(
    program: &Path,
    args: &[String],
    cwd: &str,
    env: &HashMap<String, String>,
    timeout: Duration,
) -> anyhow::Result<(std::process::ExitStatus, String, String, u128)> {
    let start = Instant::now();
    let mut cmd = Command::new(program);
    cmd.current_dir(cwd).args(args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let output = tokio::time::timeout(timeout, cmd.output()).await??;
    let took = start.elapsed().as_millis();
    Ok((
        output.status,
        truncate(&String::from_utf8_lossy(&output.stdout), 200_000),
        truncate(&String::from_utf8_lossy(&output.stderr), 50_000),
        took,
    ))
}

pub async fn atomic_write(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    use tokio::io::AsyncWriteExt;
    let parent = path.parent().unwrap_or(Path::new("."));
    let mut tmp = parent.to_path_buf();
    let unique = format!(".{}.tmp", nanoid::nanoid!(8));
    tmp.push(format!(
        "{}{}",
        path.file_name().unwrap().to_string_lossy(),
        unique
    ));
    if let Some(p) = tmp.parent() {
        tokio::fs::create_dir_all(p).await.ok();
    }
    let mut f = tokio::fs::File::create(&tmp).await?;
    f.write_all(bytes).await?;
    f.flush().await?;
    tokio::fs::rename(&tmp, path).await?;
    Ok(())
}

pub fn resolve(p: &str, cwd: &Path) -> PathBuf {
    let path = Path::new(p);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}

pub fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        let mut t = s[..max].to_string();
        t.push_str("\n... <truncated> ...");
        t
    }
}
