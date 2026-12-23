//! Phần gọi REST API của GitHub.

use anyhow::{bail, Context, Result};
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::{json, Value};
use std::time::Duration;

pub const NHAN: &str = "canh-bao";
const NGUOI_MO: &str = "github-actions[bot]";

pub struct GitHub {
    may: Client,
    goc: String,
    token: String,
}

impl GitHub {
    pub fn new(repo: &str, token: String) -> Result<Self> {
        Ok(Self {
            may: Client::builder()
                .user_agent("qlaw-canh-bao")
                .timeout(Duration::from_secs(30))
                .build()?,
            goc: format!("https://api.github.com/repos/{repo}"),
            token,
        })
    }

    /// Trả (mã HTTP, nội dung).
    fn goi(&self, yeu_cau: RequestBuilder) -> Result<(u16, Value)> {
        let r = yeu_cau
            .bearer_auth(&self.token)
            .header("Accept", "application/vnd.github+json")
            .send()?;
        let ma = r.status().as_u16();
        Ok((ma, r.json().unwrap_or(Value::Null)))
    }

    fn can_duoc(&self, duong: &str, yeu_cau: RequestBuilder) -> Result<Value> {
        let (ma, v) = self.goi(yeu_cau)?;
        if !(200..300).contains(&ma) {
            bail!("GitHub trả mã {ma} cho {duong}");
        }
        Ok(v)
    }

    pub fn lay(&self, duong: &str) -> Result<Value> {
        self.can_duoc(duong, self.may.get(format!("{}{duong}", self.goc)))
    }

    fn gui(&self, duong: &str, than: &Value) -> Result<Value> {
        self.can_duoc(
            duong,
            self.may.post(format!("{}{duong}", self.goc)).json(than),
        )
    }

    pub fn issue_dang_mo(&self) -> Result<Vec<Value>> {
        let v = self.can_duoc(
            "/issues",
            self.may.get(format!("{}/issues", self.goc)).query(&[
                ("state", "open"),
                ("labels", NHAN),
                ("creator", NGUOI_MO),
                ("per_page", "100"),
            ]),
        )?;
        Ok(v.as_array().cloned().unwrap_or_default())
    }

    pub fn mo_issue(&self, chu: &str, tieu_de: &str, than: &str) -> Result<u64> {
        let nhan = json!({"name": NHAN, "color": "d73a4a"});
        let (ma, _) = self.goi(self.may.post(format!("{}/labels", self.goc)).json(&nhan))?;
        // 422 = đã có nhãn.
        if !(200..300).contains(&ma) && ma != 422 {
            bail!("GitHub trả mã {ma} khi tạo nhãn {NHAN}");
        }
        self.gui(
            "/issues",
            &json!({"title": tieu_de, "body": than, "labels": [NHAN], "assignees": [chu]}),
        )?["number"]
            .as_u64()
            .context("GitHub không trả số issue")
    }

    pub fn dong_issue(&self, so: u64, loi_nhan: &str) -> Result<()> {
        self.gui(
            &format!("/issues/{so}/comments"),
            &json!({ "body": loi_nhan }),
        )?;
        let duong = format!("/issues/{so}");
        let than = json!({"state": "closed", "state_reason": "completed"});
        self.can_duoc(
            &duong,
            self.may.patch(format!("{}{duong}", self.goc)).json(&than),
        )?;
        Ok(())
    }
}
