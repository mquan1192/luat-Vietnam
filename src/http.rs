//! HTTP client lịch sự: giới hạn tốc độ (mặc định 1 yêu cầu/giây), thử lại có giãn cách.

use anyhow::{bail, Context, Result};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub const USER_AGENT: &str = "luat-kb-crawler/0.1 (thu thap van ban phap luat cong khai; 1 req/s)";

pub struct Fetcher {
    client: reqwest::blocking::Client,
    min_interval: Duration,
    last: Option<Instant>,
    retries: u32,
    pub requests: u64,
}

/// Nguồn trả 404 hoặc 410: địa chỉ không còn file. Tách khỏi lỗi khác (`Error::is::<KhongCon>()`)
/// vì thử lại hay chạy lại đều không lấy được.
#[derive(Debug)]
pub struct KhongCon {
    status: u16,
    url: String,
}

impl std::fmt::Display for KhongCon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HTTP {} khi tải {}", self.status, self.url)
    }
}

impl std::error::Error for KhongCon {}

pub struct Response {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

impl Fetcher {
    pub fn new(min_interval: Duration) -> Result<Self> {
        let client = reqwest::blocking::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(90))
            .connect_timeout(Duration::from_secs(20))
            // Máy chủ *.toaan.gov.vn không gửi kèm chứng chỉ trung gian (lỗi cấu hình phía họ). Thêm
            // đúng chứng chỉ đó, tải từ GlobalSign; việc kiểm tra TLS vẫn giữ nguyên.
            .add_root_certificate(
                reqwest::Certificate::from_pem(include_bytes!(
                    "chung-chi/globalsign-rsa-ov-2018.pem"
                ))
                .context("chứng chỉ trung gian hỏng")?,
            )
            .build()
            .context("không tạo được HTTP client")?;
        Ok(Self {
            client,
            min_interval,
            last: None,
            retries: 4,
            requests: 0,
        })
    }

    fn wait_turn(&mut self) {
        if let Some(t) = self.last {
            let elapsed = t.elapsed();
            if elapsed < self.min_interval {
                sleep(self.min_interval - elapsed);
            }
        }
        self.last = Some(Instant::now());
    }

    /// GET có thử lại: lỗi mạng và 429/5xx thử lại tối đa `retries` lần (2s, 4s, 8s, 16s).
    /// 4xx khác trả lỗi ngay (không cố vượt chặn).
    pub fn get(&mut self, url: &str) -> Result<Response> {
        self.send(url, |c| c.get(url))
    }

    /// Như `get` nhưng tự đặt thời gian chờ, cho file lớn ở máy chủ chậm.
    pub fn get_cho(&mut self, url: &str, cho: Duration) -> Result<Response> {
        self.send(url, |c| c.get(url).timeout(cho))
    }

    /// POST form (vd. trang ASP.NET dùng __VIEWSTATE), cùng chính sách giãn cách / thử lại.
    pub fn post_form(&mut self, url: &str, form: &[(String, String)]) -> Result<Response> {
        self.send(url, |c| c.post(url).form(form))
    }

    fn send<F>(&mut self, url: &str, mk: F) -> Result<Response>
    where
        F: Fn(&reqwest::blocking::Client) -> reqwest::blocking::RequestBuilder,
    {
        let mut attempt = 0;
        loop {
            self.wait_turn();
            self.requests += 1;
            let res = mk(&self.client).send();
            let retry_reason = match res {
                Ok(r) => {
                    let status = r.status().as_u16();
                    if r.status().is_success() {
                        let content_type = r
                            .headers()
                            .get(reqwest::header::CONTENT_TYPE)
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("")
                            .to_string();
                        let body = r
                            .bytes()
                            .with_context(|| format!("đọc thân phản hồi {url}"))?
                            .to_vec();
                        return Ok(Response {
                            status,
                            content_type,
                            body,
                        });
                    }
                    if status == 429 || status >= 500 {
                        format!("HTTP {status}")
                    } else if status == 404 || status == 410 {
                        return Err(KhongCon {
                            status,
                            url: url.to_string(),
                        }
                        .into());
                    } else {
                        bail!("HTTP {status} khi tải {url}");
                    }
                }
                Err(e) => format!("lỗi mạng: {e}"),
            };
            attempt += 1;
            if attempt > self.retries {
                bail!(
                    "bỏ qua {url} sau {} lần thử ({retry_reason})",
                    self.retries + 1
                );
            }
            let backoff = Duration::from_secs(2u64.pow(attempt));
            eprintln!(
                "  ! {retry_reason}, thử lại sau {}s: {url}",
                backoff.as_secs()
            );
            sleep(backoff);
        }
    }

    pub fn get_text(&mut self, url: &str) -> Result<String> {
        let r = self.get(url)?;
        String::from_utf8(r.body).with_context(|| format!("{url} không phải UTF-8"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read as _, Write as _};

    /// Máy chủ thử: trả đúng một phản hồi, thân gửi sau `tre`.
    fn may_chu(dau: &'static str, than: &'static str, tre: Duration) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("mở cổng");
        let url = format!("http://{}/f", l.local_addr().expect("cổng"));
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().expect("nhận kết nối");
            let _ = s.read(&mut [0; 4096]);
            let n = than.len();
            let _ = write!(
                s,
                "HTTP/1.1 {dau}\r\nContent-Length: {n}\r\nConnection: close\r\n\r\n"
            );
            sleep(tre);
            let _ = s.write_all(than.as_bytes());
        });
        url
    }

    #[test]
    fn phan_biet_file_nguon_da_mat() {
        let mut f = Fetcher::new(Duration::ZERO).unwrap();
        for (dau, mat) in [
            ("404 Not Found", true),
            ("410 Gone", true),
            ("403 Forbidden", false),
        ] {
            let url = may_chu(dau, "", Duration::ZERO);
            let e = f.get(&url).err().expect("phải lỗi");
            assert_eq!(e.is::<KhongCon>(), mat, "{dau}");
            assert_eq!(e.to_string(), format!("HTTP {} khi tải {url}", &dau[..3]));
        }
        assert_eq!(f.requests, 3, "4xx không thử lại");
    }

    #[test]
    fn get_cho_dung_thoi_gian_cho_rieng() {
        let mut f = Fetcher::new(Duration::ZERO).unwrap();
        let tre = Duration::from_millis(400);
        let url = may_chu("200 OK", "abc", tre);
        assert!(f.get_cho(&url, Duration::from_millis(100)).is_err());
        let url = may_chu("200 OK", "abc", tre);
        let r = f.get_cho(&url, Duration::from_secs(10)).unwrap();
        assert_eq!(r.body, b"abc");
    }
}
