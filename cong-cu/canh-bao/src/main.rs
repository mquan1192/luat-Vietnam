//! Canh QLaw và báo cho chủ repo bằng issue GitHub (GitHub tự gửi email, thông báo trên điện thoại).
//!
//! Chạy bởi workflow canh-bao. Để riêng khỏi gói `luat`: build nhanh, và mã của trang có hỏng thì
//! phần canh vẫn chạy. Bốn mục, mỗi mục nhiều nhất một issue đang mở:
//!
//! - `lich-thu`: lượt thu ban đêm (workflow cap-nhat) lỗi, hoặc không chạy
//! - `du-lieu-cu`: ngày "tổng hợp đến" trên main hoặc trên trang quá cũ
//! - `trang`: trang không trả lời `/trang-thai`
//! - `ai`: một phần AI ngừng trả lời
//!
//! Ổn trở lại thì issue được đóng. Không kiểm được (vd. trang không vào được thì không biết AI ra
//! sao) thì giữ nguyên. Repo công khai nên nội dung issue không nêu địa chỉ, tên máy hay thông báo lỗi.
//!
//! Biến môi trường:
//! - `GH_TOKEN`, `GITHUB_REPOSITORY`: do Actions cấp
//! - `LUAT_SITE_URL`: địa chỉ trang; trống thì không kiểm trang và AI
//! - `LUAT_CANH_BAO_NGAY`: dữ liệu cũ hơn chừng này ngày thì báo (mặc định 4)
//! - `LUAT_AI_CAN`: phần AI bắt buộc phải bật (mặc định "tim_nghia,doc_ky")
//!
//! Tùy chọn: `--thu` mở rồi đóng một issue thử; `--xem` chỉ in việc sẽ làm, không ghi gì.

mod danh_gia;
mod github;

use anyhow::{Context, Result};
use chrono::Utc;
use danh_gia::{danh_gia, dau, doi_chieu, ngay_vn, DuKien, Trang, Viec};
use github::GitHub;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;

/// Đọc biến môi trường; trống coi như chưa đặt (Actions điền chuỗi rỗng cho biến không có).
fn bien(ten: &str) -> Option<String> {
    std::env::var(ten)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn can_thu_lai(v: &Value) -> bool {
    v["ai"].as_object().is_some_and(|ai| {
        ai.values()
            .any(|x| matches!(x.as_str(), Some("loi" | "chua-kiem")))
    })
}

fn goi_mot_lan(may: &reqwest::blocking::Client, url: &str) -> Result<Value, String> {
    let r = may
        .get(url)
        .send()
        .map_err(|_| "không kết nối được hoặc quá hạn chờ")?;
    if !r.status().is_success() {
        return Err(format!("trang trả mã {}", r.status().as_u16()));
    }
    let mut b = Vec::new();
    r.take(20_000)
        .read_to_end(&mut b)
        .map_err(|_| "không kết nối được hoặc quá hạn chờ")?;
    serde_json::from_slice::<Value>(&b)
        .ok()
        .filter(|v| v.get("ai").is_some())
        .ok_or_else(|| "trang trả nội dung không đúng".into())
}

/// Gọi `/trang-thai` tối đa ba lần. Lỗi hoặc AI báo lỗi thì thử lại sau `nghi` (dài hơn 60 giây trang
/// nhớ kết quả), để một lúc chập chờn không thành cảnh báo.
fn goi_trang(site_url: &str, nghi: Duration) -> Result<Trang> {
    let may = reqwest::blocking::Client::builder()
        .user_agent("qlaw-canh-bao")
        .timeout(Duration::from_secs(60))
        .build()?;
    let url = format!("{}/trang-thai", site_url.trim_end_matches('/'));
    let mut trang = None;
    let mut loi = String::new();
    for lan in 0..3 {
        if lan > 0 {
            std::thread::sleep(nghi);
        }
        match goi_mot_lan(&may, &url) {
            Ok(v) => {
                let xong = !can_thu_lai(&v);
                trang = Some(v);
                if xong {
                    break;
                }
            }
            Err(e) => loi = e,
        }
    }
    Ok(trang.map_or(Trang::KhongTraLoi(loi), Trang::TraLoi))
}

fn thu_thap(gh: &GitHub, site_url: Option<&str>) -> Result<DuKien> {
    // Lượt chạy thử từ nhánh khác không tính là lượt thu.
    let runs = gh.lay("/actions/workflows/cap-nhat.yml/runs?branch=main&per_page=20")?;
    let den_main = std::fs::read("data/catalog.json")
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| v["tong_hop_den"].as_str().map(String::from));
    let prs = gh.lay("/pulls?state=open&base=main&per_page=100")?;
    Ok(DuKien {
        runs: runs["workflow_runs"]
            .as_array()
            .context("GitHub không trả danh sách lượt chạy")?
            .clone(),
        den_main,
        pr_cho: prs
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| {
                p["head"]["ref"]
                    .as_str()
                    .is_some_and(|r| r.starts_with("du-lieu/"))
            })
            .filter_map(|p| p["number"].as_u64())
            .collect(),
        trang: match site_url {
            Some(u) => goi_trang(u, Duration::from_secs(65))?,
            None => Trang::ChuaDatDiaChi,
        },
    })
}

fn main() -> Result<()> {
    let co = |ten: &str| std::env::args().skip(1).any(|a| a == ten);
    let repo = bien("GITHUB_REPOSITORY").context("thiếu GITHUB_REPOSITORY")?;
    let chu = repo.split('/').next().unwrap_or(&repo);
    let gh = GitHub::new(&repo, bien("GH_TOKEN").context("thiếu GH_TOKEN")?)?;
    let now = Utc::now();

    if co("--thu") {
        let so = gh.mo_issue(
            chu,
            "Thử cảnh báo QLaw",
            &format!("@{chu} đây là tin thử. Nhận được là cảnh báo đã tới nơi."),
        )?;
        gh.dong_issue(so, "Chỉ là thử, đóng luôn.")?;
        println!("Đã mở và đóng issue thử #{so}.");
        return Ok(());
    }

    let site_url = bien("LUAT_SITE_URL");
    let so_ngay = match bien("LUAT_CANH_BAO_NGAY") {
        Some(v) => v.parse().context("LUAT_CANH_BAO_NGAY phải là số ngày")?,
        None => 4,
    };
    let ai_can = bien("LUAT_AI_CAN").unwrap_or_else(|| "tim_nghia,doc_ky".into());
    let ai_can: Vec<&str> = ai_can.split(',').map(str::trim).collect();
    if site_url.is_none() {
        println!("::notice::Chưa đặt biến LUAT_SITE_URL: chưa kiểm trang và AI.");
    }

    let kq = danh_gia(
        &thu_thap(&gh, site_url.as_deref())?,
        &repo,
        so_ngay,
        &ai_can,
        now,
    );
    for (muc, k) in &kq {
        println!("{}: {}", muc.khoa(), k.ten());
        for d in k.dong() {
            println!("  {d}");
        }
    }

    for viec in doi_chieu(&kq, &gh.issue_dang_mo()?) {
        if co("--xem") {
            println!("sẽ làm: {viec:?}");
            continue;
        }
        match viec {
            Viec::Mo(muc, dong) => {
                let mut than = format!(
                    "{}\n@{chu} phát hiện lúc {} (giờ Việt Nam):\n\n",
                    dau(muc),
                    ngay_vn(now)
                );
                for d in dong {
                    than.push_str(&format!("- {d}\n"));
                }
                than.push_str("\nIssue này tự đóng khi mọi thứ ổn lại.");
                let so = gh.mo_issue(chu, muc.tieu_de(), &than)?;
                println!("Mở issue #{so} ({}).", muc.khoa());
            }
            Viec::Dong(muc, so) => {
                gh.dong_issue(
                    so,
                    &format!("Đã ổn lại lúc {} (giờ Việt Nam).", ngay_vn(now)),
                )?;
                println!("Đóng issue #{so} ({}).", muc.khoa());
            }
        }
    }
    Ok(())
}
