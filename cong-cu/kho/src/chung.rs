//! Hàm dùng chung của các công cụ.

use anyhow::{bail, Context, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

pub fn doc_json<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T> {
    let b = std::fs::read(p).with_context(|| format!("đọc {}", p.display()))?;
    serde_json::from_slice(&b).with_context(|| format!("đọc {}", p.display()))
}

/// Ghi JSON thụt lề `le` dấu cách, có xuống dòng cuối file.
pub fn ghi_json<T: Serialize>(p: &Path, v: &T, le: usize) -> Result<()> {
    let le = " ".repeat(le);
    let mut b = Vec::new();
    let kieu = serde_json::ser::PrettyFormatter::with_indent(le.as_bytes());
    v.serialize(&mut serde_json::Serializer::with_formatter(&mut b, kieu))?;
    b.push(b'\n');
    std::fs::write(p, b).with_context(|| format!("ghi {}", p.display()))
}

pub fn so_nhan() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get())
}

/// Chạy `f` cho từng việc trên `luong` luồng, trả kết quả đúng thứ tự việc.
pub fn song_song<T: Sync, R: Send>(viec: &[T], luong: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let tiep = AtomicUsize::new(0);
    let ra = Mutex::new(Vec::with_capacity(viec.len()));
    std::thread::scope(|s| {
        for _ in 0..luong.clamp(1, viec.len().max(1)) {
            s.spawn(|| loop {
                let i = tiep.fetch_add(1, Ordering::Relaxed);
                let Some(v) = viec.get(i) else { break };
                let r = f(v);
                ra.lock().expect("luồng khác đã hỏng").push((i, r));
            });
        }
    });
    let mut ra = ra.into_inner().expect("luồng khác đã hỏng");
    ra.sort_by_key(|(i, _)| *i);
    ra.into_iter().map(|(_, r)| r).collect()
}

/// Chạy lệnh ngoài, trả phần in ra; lệnh lỗi thì kèm thông báo của nó.
pub fn chay_lenh(c: &mut Command) -> Result<Vec<u8>> {
    let ten = c.get_program().to_string_lossy().into_owned();
    let o = c
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("không chạy được {ten}"))?;
    if !o.status.success() {
        bail!("{ten} lỗi: {}", String::from_utf8_lossy(&o.stderr).trim());
    }
    Ok(o.stdout)
}

/// Chuyển file bằng LibreOffice; `ho_so` là thư mục hồ sơ riêng để nhiều lượt chạy song song được.
pub fn soffice(ho_so: &Path, dinh_dang: &str, ra: &Path, tep: &[std::path::PathBuf]) -> Result<()> {
    chay_lenh(
        Command::new("soffice")
            .arg(format!("-env:UserInstallation=file://{}", ho_so.display()))
            .args(["--headless", "--convert-to", dinh_dang, "--outdir"])
            .arg(ra)
            .args(tep),
    )?;
    Ok(())
}
