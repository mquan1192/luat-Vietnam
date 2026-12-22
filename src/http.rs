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
