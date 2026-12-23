//! Tìm theo nghĩa: mỗi điều của luật, nghị định, văn bản hợp nhất được mô hình ngôn ngữ nhỏ
//! (multilingual-e5-small, bản ONNX lượng tử hóa 8 bit, chạy CPU) đổi thành một vectơ 384 chiều.
//! Câu hỏi nói đời thường ("bị đuổi việc vô cớ thì được bồi thường gì") không dùng chữ của luật
//! nên tìm theo từ hay trượt; vectơ của câu hỏi nằm gần vectơ của điều nói về cùng việc.
//!
//! - `luat nhung` dựng kho vectơ `<chỉ mục>/nghia/` (chỉ tính lại điều mới hoặc đổi nội dung).
//! - `luat-web` nạp kho và mô hình nếu có; thiếu một trong hai thì chỉ tìm theo từ như trước.
//!
//! ONNX Runtime nạp lúc chạy từ `libonnxruntime.so` (không liên kết vào file chạy), nên bản
//! phát hành không đòi glibc mới hơn và máy không dùng tính năng này không cần cài gì thêm.

use crate::build::VanBan;
use crate::structure::Kind;
use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Số chiều vectơ của multilingual-e5-small.
pub const CHIEU: usize = 384;
/// Thư mục kho vectơ bên trong thư mục chỉ mục.
pub const THU_MUC: &str = "nghia";
/// Tên mô hình ghi vào kho: đổi mô hình thì kho cũ không dùng lại.
pub const MO_HINH: &str = "multilingual-e5-small-q8";
/// Revision của bản ONNX (Xenova/multilingual-e5-small) mà `deploy/tai-mo-hinh.sh` tải. Bộ ba
/// mô hình, revision, pooling phải trùng với dịch vụ qai-embed (`crate::nghia_xa`); đổi một trong
/// ba là phải tính lại cả kho.
pub const REVISION: &str = "761b726dd34fb83930e26aab4e9ac3899aa1fa78";
/// Cách gộp vectơ token thành vectơ đoạn.
pub const POOLING: &str = "mean";
/// Mô hình đọc tối đa chừng này token của mỗi đoạn (kể cả hai token đầu, cuối).
pub const TOKEN_TOI_DA: usize = 192;
pub const FILE_MO_HINH: &str = "model_quantized.onnx";
pub const FILE_TACH_TU: &str = "tokenizer.json";
pub const FILE_THU_VIEN: &str = "libonnxruntime.so";
/// Thư mục mô hình mặc định, tính từ thư mục dữ liệu.
pub const THU_MUC_MO_HINH: &str = "mo-hinh";
/// Mô hình xếp lại (cross-encoder) nằm trong thư mục con này của thư mục mô hình:
/// cross-encoder/mmarco-mMiniLMv2-L12-H384-v1 (Apache-2.0), bản ONNX 8 bit `model_quint8_avx2`.
pub const THU_MUC_XEP_LAI: &str = "xep-lai";
pub const XEP_LAI_TEN: &str = "mmarco-mMiniLMv2-L12";
pub const FILE_XEP_LAI: &str = "model.onnx";
/// Mỗi cặp (câu hỏi, điều) đưa vào mô hình xếp lại tối đa chừng này token.
pub const XEP_LAI_TOKEN: usize = 256;
/// Câu hỏi dài hơn chừng này token thì cắt bớt khi xếp lại.
const XEP_LAI_TOKEN_HOI: usize = 64;
/// Mô hình đọc kỹ (cross-encoder lớn, chuyên tiếng Việt) nằm trong thư mục con này của thư mục mô
/// hình, có bộ tách từ riêng: AITeamVN/Vietnamese_Reranker (Apache-2.0), bản ONNX 8 bit tự chuyển.
pub const THU_MUC_DOC_KY: &str = "doc-ky";
pub const DOC_KY_TEN: &str = "Vietnamese_Reranker";
/// 16 ký tự đầu mã SHA-256 của `doc-ky/model.onnx` mà ngưỡng điểm trong `web::ai_chon` đã đo.
pub const DOC_KY_REVISION: &str = "1e09ffa0d383ba15";
/// Mỗi cặp (câu hỏi, điều) đưa vào mô hình đọc kỹ tối đa chừng này token.
pub const DOC_KY_TOKEN: usize = 512;
/// Số đoạn mô hình xếp lại chấm trong một lần chạy.
const XEP_LAI_LO: usize = 4;

/// Loại văn bản gốc của một vấn đề. Mặc định kho vectơ chứa mọi văn bản; `luat nhung --chi-goc`
/// chỉ nhúng các loại này (kho nhỏ hơn, thông tư và quyết định khi đó chỉ tìm được theo từ).
pub const LOAI_GOC: [&str; 7] = [
    "Luật",
    "Bộ luật",
    "Hiến pháp",
    "Pháp lệnh",
    "Nghị định",
    "Văn bản hợp nhất",
    "Nghị quyết",
];

/// Một điều trong kho vectơ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Muc {
    /// Mã văn bản.
    pub id: String,
    /// Neo của điều trên trang văn bản ("dieu-66").
    pub anchor: String,
    /// Băm của đoạn văn đã nhúng: nội dung không đổi thì dùng lại vectơ cũ.
    pub bam: u64,
}

/// Kho vectơ: mỗi mục một vectơ `CHIEU` số nguyên 8 bit (vectơ đơn vị nhân 127).
#[derive(Default)]
pub struct Kho {
    pub muc: Vec<Muc>,
    pub vec: Vec<i8>,
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in MO_HINH.bytes().chain([0]).chain(s.bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn cat(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

/// Đoạn văn của từng điều đưa vào mô hình: tên văn bản, tên mục chứa điều, tên điều và phần đầu
/// nội dung (mô hình chỉ đọc 192 token đầu). Trả (neo, đoạn văn).
pub fn cac_doan(d: &VanBan, loai: &str, trich_yeu: &str) -> Vec<(String, String)> {
    let ten = trich_yeu.trim();
    let dau = if ten.to_lowercase().starts_with(&loai.to_lowercase()) {
        ten.to_string()
    } else {
        format!("{loai} {ten}")
    };
    let dau = cat(&dau, 160);
    let mut muc = String::new();
    let mut out = Vec::new();
    for n in &d.cau_truc {
        match n.kind {
            Kind::Phan | Kind::Chuong | Kind::PhuLuc => muc.clear(),
            Kind::Muc => muc = n.tieu_de.trim().to_string(),
            _ => {}
        }
        if n.kind != Kind::Dieu {
            continue;
        }
        let than = n.noi_dung.join(" ");
        let ten_dieu = n.tieu_de.trim();
        if than.chars().count() < 20 && ten_dieu.is_empty() {
            continue;
        }
        let ngu_canh = if muc.is_empty() {
            String::new()
        } else {
            format!("{muc}. ")
        };
        let doan = format!("{dau}. {ngu_canh}Điều {}. {ten_dieu}. {than}", n.so);
        out.push((
            crate::web::search::anchor_of(&n.so),
            cat(&doan, 1400).to_string(),
        ));
    }
    out
}

/// Vectơ đơn vị → 8 bit.
pub fn luong_tu(v: &[f32]) -> Vec<i8> {
    v.iter()
        .map(|x| (x * 127.0).round().clamp(-127.0, 127.0) as i8)
        .collect()
}

impl Kho {
    pub fn len(&self) -> usize {
        self.muc.len()
    }

    pub fn is_empty(&self) -> bool {
        self.muc.is_empty()
    }

    /// Đọc kho ở `dir`. Chưa có kho, kho của mô hình khác hoặc file lệch nhau: trả kho rỗng.
    pub fn doc(dir: &Path) -> Result<Kho> {
        let Ok(dau) = fs::read_to_string(dir.join("kho.json")) else {
            return Ok(Kho::default());
        };
        let dau: serde_json::Value = serde_json::from_str(&dau).unwrap_or_default();
        if dau["mo_hinh"] != MO_HINH || dau["chieu"] != CHIEU as u64 {
            return Ok(Kho::default());
        }
        // Kho ghi trước bản 0.1.8 không có hai khóa này: tên mô hình đã đủ xác định chúng.
        let lech = |k: &str, v: &str| !dau[k].is_null() && dau[k] != v;
        if lech("revision", REVISION) || lech("pooling", POOLING) {
            return Ok(Kho::default());
        }
        let ds = fs::read_to_string(dir.join("muc.tsv")).context("đọc muc.tsv của kho vectơ")?;
        let mut muc = Vec::new();
        for l in ds.lines() {
            let mut p = l.split('\t');
            let (Some(id), Some(anchor), Some(bam)) = (p.next(), p.next(), p.next()) else {
                bail!("dòng hỏng trong muc.tsv của kho vectơ: {l}");
            };
            muc.push(Muc {
                id: id.to_string(),
                anchor: anchor.to_string(),
                bam: u64::from_str_radix(bam, 16).context("băm trong muc.tsv")?,
            });
        }
        let raw = fs::read(dir.join("vec.i8")).context("đọc vec.i8 của kho vectơ")?;
        if raw.len() != muc.len() * CHIEU {
            eprintln!(
                "Kho vectơ ở {} lệch (muc.tsv {} dòng, vec.i8 {} byte): bỏ qua.",
                dir.display(),
                muc.len(),
                raw.len()
            );
            return Ok(Kho::default());
        }
        let vec = raw.into_iter().map(|b| b as i8).collect();
        Ok(Kho { muc, vec })
    }

    /// Ghi kho: viết file tạm rồi đổi tên, file đầu mục viết sau cùng.
    pub fn ghi(&self, dir: &Path) -> Result<()> {
        fs::create_dir_all(dir).with_context(|| format!("tạo {}", dir.display()))?;
        let ghi = |ten: &str, du_lieu: &[u8]| -> Result<()> {
            let tam = dir.join(format!("{ten}.tam"));
            fs::write(&tam, du_lieu).with_context(|| format!("ghi {}", tam.display()))?;
            fs::rename(&tam, dir.join(ten)).with_context(|| format!("đổi tên {}", tam.display()))
        };
        // Xóa đầu mục trước: bị ngắt giữa chừng thì lần sau thấy kho rỗng, không đọc file lệch.
        let _ = fs::remove_file(dir.join("kho.json"));
        let bytes: Vec<u8> = self.vec.iter().map(|&b| b as u8).collect();
        ghi("vec.i8", &bytes)?;
        let mut ds = String::new();
        for m in &self.muc {
            ds.push_str(&format!("{}\t{}\t{:016x}\n", m.id, m.anchor, m.bam));
        }
        ghi("muc.tsv", ds.as_bytes())?;
        let dau = serde_json::json!({
            "mo_hinh": MO_HINH,
            "revision": REVISION,
            "pooling": POOLING,
            "chieu": CHIEU,
            "so_muc": self.muc.len(),
        });
        ghi("kho.json", serde_json::to_string_pretty(&dau)?.as_bytes())
    }

    /// `k` mục gần vectơ câu hỏi nhất: (vị trí mục, độ giống cosin), giống nhất trước.
    pub fn gan(&self, q: &[f32], k: usize) -> Vec<(usize, f32)> {
        if q.len() != CHIEU || self.is_empty() || k == 0 {
            return Vec::new();
        }
        let q: Vec<i32> = luong_tu(q).into_iter().map(i32::from).collect();
        let mut diem: Vec<(i32, usize)> = self
            .vec
            .as_chunks::<CHIEU>()
            .0
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let s: i32 = v.iter().zip(&q).map(|(&a, &b)| a as i32 * b).sum();
                (s, i)
            })
            .collect();
        let k = k.min(diem.len());
        diem.select_nth_unstable_by(k - 1, |a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        diem.truncate(k);
        diem.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        diem.into_iter()
            .map(|(s, i)| (i, s as f32 / (127.0 * 127.0)))
            .collect()
    }
}

/// Thư mục mô hình có đủ file để chạy không (không nạp thử).
pub fn co_mo_hinh(dir: &Path) -> bool {
    dir.join(FILE_MO_HINH).is_file() && dir.join(FILE_TACH_TU).is_file()
}

/// Thư mục mô hình xếp lại có đủ file không. Mô hình này dùng chung bộ tách từ với mô hình nhúng
/// (hai bên cùng bảng từ của XLM-RoBERTa).
pub fn co_xep_lai(dir: &Path) -> bool {
    dir.join(THU_MUC_XEP_LAI).join(FILE_XEP_LAI).is_file() && dir.join(FILE_TACH_TU).is_file()
}

/// Thư mục mô hình có đủ file của mô hình đọc kỹ không.
pub fn co_doc_ky(dir: &Path) -> bool {
    let d = dir.join(THU_MUC_DOC_KY);
    d.join(FILE_XEP_LAI).is_file() && d.join(FILE_TACH_TU).is_file()
}

/// Đường dẫn `libonnxruntime.so`: biến môi trường `ORT_DYLIB_PATH`, hoặc file trong thư mục mô hình.
pub fn thu_vien(dir: &Path) -> PathBuf {
    std::env::var_os("ORT_DYLIB_PATH")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| dir.join(FILE_THU_VIEN))
}

#[cfg(feature = "nghia")]
pub(crate) mod chay {
    use super::*;
    use ort::environment::Environment;
    use ort::session::Session;
    use ort::value::Tensor;
    use std::sync::{Arc, Mutex, OnceLock, Weak};

    /// Mã token kết câu `</s>` của XLM-RoBERTa.
    const KET: i64 = 2;

    /// Môi trường ONNX Runtime dùng chung cho cả tiến trình (thư viện chỉ nạp một lần).
    fn moi_truong(lib: &Path) -> Result<&'static Environment> {
        static MT: OnceLock<std::result::Result<Environment, String>> = OnceLock::new();
        MT.get_or_init(|| {
            if !lib.is_file() {
                return Err(format!("không thấy {}", lib.display()));
            }
            ort::init_from(lib)
                .map_err(|e| format!("nạp {}: {e}", lib.display()))?
                .with_name("luat")
                .build()
                .map_err(|e| format!("khởi tạo ONNX Runtime: {e}"))
        })
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
    }

    /// Bộ tách từ (chiếm hơn 100 MB khi nạp): các mô hình đang dùng cùng một file thì chung một bản.
    fn bo_tach(p: &Path) -> Result<Arc<tokenizers::Tokenizer>> {
        static DA_NAP: Mutex<Vec<(PathBuf, Weak<tokenizers::Tokenizer>)>> = Mutex::new(Vec::new());
        let mut ds = DA_NAP
            .lock()
            .map_err(|_| anyhow::anyhow!("khóa bộ tách từ hỏng"))?;
        ds.retain(|(_, t)| t.strong_count() > 0);
        if let Some(t) = ds
            .iter()
            .find(|(d, _)| d == p)
            .and_then(|(_, t)| t.upgrade())
        {
            return Ok(t);
        }
        let t = Arc::new(
            tokenizers::from_file(p).map_err(|e| anyhow::anyhow!("đọc {}: {e}", p.display()))?,
        );
        ds.push((p.to_path_buf(), Arc::downgrade(&t)));
        Ok(t)
    }

    /// Một mô hình ONNX bất kỳ cùng bộ tách từ của nó (dùng cho mô hình xếp lại).
    pub struct MoHinhTho {
        tach: Arc<tokenizers::Tokenizer>,
        pub phien: Mutex<Session>,
    }

    impl MoHinhTho {
        pub fn mo(lib: &Path, mo_hinh: &Path, tach: &Path, luong: usize) -> Result<Self> {
            let mt = moi_truong(lib)?;
            let tach = bo_tach(tach)?;
            let phien = Session::builder(mt)?
                .with_intra_threads(luong.max(1))
                .map_err(|e| anyhow::anyhow!("đặt số luồng: {e}"))?
                .commit_from_file(mo_hinh)
                .with_context(|| format!("nạp {}", mo_hinh.display()))?;
            Ok(MoHinhTho {
                tach,
                phien: Mutex::new(phien),
            })
        }

        /// Mã token (không token đặc biệt), lỗi thì rỗng.
        pub fn ma(&self, van: &str) -> Vec<i64> {
            self.tach
                .encode(van, &tokenizers::EncodeOptions::no_specials())
                .wait()
                .ok()
                .and_then(|m| {
                    m.first()
                        .map(|x| x.ids().iter().map(|&i| i as i64).collect())
                })
                .unwrap_or_default()
        }
    }

    /// Mô hình nhúng: bộ tách từ và một phiên ONNX Runtime.
    pub struct MoHinh {
        tach: Arc<tokenizers::Tokenizer>,
        phien: Mutex<Session>,
    }

    impl MoHinh {
        /// Nạp mô hình ở `dir` (xem `FILE_*`), chạy `luong` luồng cho một lần nhúng.
        pub fn mo(dir: &Path, luong: usize) -> Result<Self> {
            let mt = moi_truong(&thu_vien(dir))?;
            let tach = bo_tach(&dir.join(FILE_TACH_TU))?;
            let phien = Session::builder(mt)?
                .with_intra_threads(luong.max(1))
                .map_err(|e| anyhow::anyhow!("đặt số luồng: {e}"))?
                .commit_from_file(dir.join(FILE_MO_HINH))
                .with_context(|| format!("nạp {FILE_MO_HINH}"))?;
            Ok(MoHinh {
                tach,
                phien: Mutex::new(phien),
            })
        }

        fn nhung(&self, van: &str) -> Result<Vec<f32>> {
            let ma = self
                .tach
                .encode(van, &tokenizers::EncodeOptions::default())
                .wait()
                .map_err(|e| anyhow::anyhow!("tách từ: {e}"))?;
            let Some(ma) = ma.first() else {
                bail!("bộ tách từ không trả kết quả");
            };
            let mut ids: Vec<i64> = ma.ids().iter().map(|&x| x as i64).collect();
            if ids.len() > TOKEN_TOI_DA {
                ids.truncate(TOKEN_TOI_DA - 1);
                ids.push(KET);
            }
            let n = ids.len();
            if n == 0 {
                bail!("đoạn văn rỗng");
            }
            let mut phien = self
                .phien
                .lock()
                .map_err(|_| anyhow::anyhow!("khóa phiên mô hình hỏng"))?;
            let ra = phien.run(ort::inputs! {
                "input_ids" => Tensor::from_array(([1usize, n], ids))?,
                "attention_mask" => Tensor::from_array(([1usize, n], vec![1i64; n]))?,
                "token_type_ids" => Tensor::from_array(([1usize, n], vec![0i64; n]))?,
            })?;
            let (_, an) = ra[0].try_extract_tensor::<f32>()?;
            if an.len() != n * CHIEU {
                bail!("mô hình trả {} số, chờ {}", an.len(), n * CHIEU);
            }
            // Trung bình các token rồi chuẩn hóa về vectơ đơn vị.
            let mut v = vec![0f32; CHIEU];
            for hang in an.as_chunks::<CHIEU>().0 {
                for (a, b) in v.iter_mut().zip(hang) {
                    *a += b;
                }
            }
            let dai = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            if dai == 0.0 || !dai.is_finite() {
                bail!("vectơ không hợp lệ");
            }
            for x in &mut v {
                *x /= dai;
            }
            Ok(v)
        }

        /// Vectơ của một câu hỏi.
        pub fn nhung_cau_hoi(&self, q: &str) -> Result<Vec<f32>> {
            self.nhung(&format!("query: {q}"))
        }

        /// Vectơ của một đoạn văn bản.
        pub fn nhung_doan(&self, doan: &str) -> Result<Vec<f32>> {
            self.nhung(&format!("passage: {doan}"))
        }
    }
}

#[cfg(feature = "nghia")]
mod xep {
    use super::*;
    use ort::value::Tensor;

    /// Mô hình xếp lại (cross-encoder): chấm mức hợp giữa câu hỏi và từng điều.
    pub struct XepLai {
        mh: chay::MoHinhTho,
        /// Số token tối đa của một cặp (câu hỏi, đoạn).
        token: usize,
    }

    impl XepLai {
        /// Nạp mô hình ở `<dir>/xep-lai`, chạy `luong` luồng.
        pub fn mo(dir: &Path, luong: usize) -> Result<Self> {
            let d = dir.join(THU_MUC_XEP_LAI);
            Ok(XepLai {
                mh: chay::MoHinhTho::mo(
                    &thu_vien(dir),
                    &d.join(FILE_XEP_LAI),
                    &dir.join(FILE_TACH_TU),
                    luong,
                )?,
                token: XEP_LAI_TOKEN,
            })
        }

        /// Nạp mô hình đọc kỹ ở `<dir>/doc-ky`, chạy `luong` luồng.
        pub fn mo_doc_ky(dir: &Path, luong: usize) -> Result<Self> {
            let d = dir.join(THU_MUC_DOC_KY);
            Ok(XepLai {
                mh: chay::MoHinhTho::mo(
                    &thu_vien(dir),
                    &d.join(FILE_XEP_LAI),
                    &d.join(FILE_TACH_TU),
                    luong,
                )?,
                token: DOC_KY_TOKEN,
            })
        }

        /// Điểm của từng đoạn với câu hỏi (cao = hợp hơn), cùng thứ tự với `doan`.
        pub fn cham(&self, q: &str, doan: &[String]) -> Result<Vec<f32>> {
            if doan.is_empty() {
                return Ok(Vec::new());
            }
            let mut hoi = self.mh.ma(q);
            hoi.truncate(XEP_LAI_TOKEN_HOI);
            let con = self.token.saturating_sub(hoi.len() + 4).max(16);
            // Cặp của XLM-RoBERTa: <s> câu hỏi </s></s> đoạn </s>.
            let cap: Vec<Vec<i64>> = doan
                .iter()
                .map(|d| {
                    let mut p = self.mh.ma(d);
                    p.truncate(con);
                    let mut v = Vec::with_capacity(hoi.len() + p.len() + 4);
                    v.push(0);
                    v.extend_from_slice(&hoi);
                    v.extend_from_slice(&[2, 2]);
                    v.extend_from_slice(&p);
                    v.push(2);
                    v
                })
                .collect();
            // Chấm từng lô nhỏ các đoạn dài gần bằng nhau: ít đệm, bộ nhớ tạm của ONNX Runtime
            // chỉ bằng một lô (ONNX Runtime giữ lại vùng nhớ này tới khi thoát).
            let mut thu_tu: Vec<usize> = (0..cap.len()).collect();
            thu_tu.sort_by_key(|&i| std::cmp::Reverse(cap[i].len()));
            let mut kq = vec![0f32; cap.len()];
            let mut phien = self
                .mh
                .phien
                .lock()
                .map_err(|_| anyhow::anyhow!("khóa phiên xếp lại hỏng"))?;
            for lo in thu_tu.chunks(XEP_LAI_LO) {
                let (n, dai) = (lo.len(), cap[lo[0]].len());
                let mut ids = Vec::with_capacity(n * dai);
                let mut mask = Vec::with_capacity(n * dai);
                for v in lo.iter().map(|&i| &cap[i]) {
                    ids.extend_from_slice(v);
                    mask.extend(std::iter::repeat_n(1i64, v.len()));
                    // Đệm bằng <pad> (mã 1).
                    ids.extend(std::iter::repeat_n(1i64, dai - v.len()));
                    mask.extend(std::iter::repeat_n(0i64, dai - v.len()));
                }
                let ra = phien.run(ort::inputs! {
                    "input_ids" => Tensor::from_array(([n, dai], ids))?,
                    "attention_mask" => Tensor::from_array(([n, dai], mask))?,
                })?;
                let (_, diem) = ra[0].try_extract_tensor::<f32>()?;
                if diem.len() != n {
                    bail!("mô hình xếp lại trả {} số, chờ {n}", diem.len());
                }
                for (&i, &d) in lo.iter().zip(diem) {
                    kq[i] = d;
                }
            }
            Ok(kq)
        }
    }
}

#[cfg(not(feature = "nghia"))]
mod xep {
    use super::*;

    pub struct XepLai;

    impl XepLai {
        pub fn mo(_dir: &Path, _luong: usize) -> Result<Self> {
            bail!("bản build này không có mô hình xếp lại (thiếu tính năng `nghia`)")
        }

        pub fn mo_doc_ky(_dir: &Path, _luong: usize) -> Result<Self> {
            bail!("bản build này không có mô hình đọc kỹ (thiếu tính năng `nghia`)")
        }

        pub fn cham(&self, _q: &str, _doan: &[String]) -> Result<Vec<f32>> {
            bail!("không có mô hình xếp lại")
        }
    }
}

pub use xep::XepLai;

#[cfg(not(feature = "nghia"))]
mod chay {
    use super::*;

    /// Bản build không bật tính năng `nghia`: không nạp được mô hình.
    pub struct MoHinh;

    impl MoHinh {
        pub fn mo(_dir: &Path, _luong: usize) -> Result<Self> {
            bail!("bản build này không có tìm theo nghĩa (thiếu tính năng `nghia`)")
        }

        pub fn nhung_cau_hoi(&self, _q: &str) -> Result<Vec<f32>> {
            bail!("không có mô hình")
        }

        pub fn nhung_doan(&self, _doan: &str) -> Result<Vec<f32>> {
            bail!("không có mô hình")
        }
    }
}

pub use chay::MoHinh;

/// Kết quả một lần `luat nhung`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ThongKe {
    /// Số điều trong kho sau khi dựng.
    pub tong: usize,
    /// Số điều phải tính vectơ mới.
    pub moi: usize,
    /// Số điều dùng lại vectơ cũ.
    pub giu: usize,
    /// Số điều tính lỗi (bỏ qua).
    pub loi: usize,
}

#[derive(serde::Deserialize)]
struct DanhMuc {
    van_ban: Vec<DongDanhMuc>,
}

#[derive(serde::Deserialize)]
struct DongDanhMuc {
    id: String,
    #[serde(default)]
    loai: String,
    #[serde(default)]
    trich_yeu: String,
}

/// Mọi điều cần có vectơ: (mục, đoạn văn). `chi_goc` = chỉ các loại trong `LOAI_GOC`.
pub fn liet_ke(data_root: &Path, chi_goc: bool) -> Result<Vec<(Muc, String)>> {
    let mut ds: Vec<DongDanhMuc> = Vec::new();
    let chinh = data_root.join("data/catalog.json");
    let dm: DanhMuc = serde_json::from_slice(
        &fs::read(&chinh).with_context(|| format!("đọc {}", chinh.display()))?,
    )?;
    ds.extend(dm.van_ban);
    if let Ok(b) = fs::read(
        data_root
            .join(crate::build::GOI_DIR)
            .join("data/catalog.json"),
    ) {
        let dm: DanhMuc = serde_json::from_slice(&b).context("đọc danh mục gói")?;
        ds.extend(dm.van_ban);
    }
    let mut out = Vec::new();
    for c in ds {
        if chi_goc && !LOAI_GOC.contains(&c.loai.as_str()) {
            continue;
        }
        let d = crate::web::search::load_doc(data_root, &c.id)?;
        for (anchor, doan) in cac_doan(&d, &c.loai, &c.trich_yeu) {
            out.push((
                Muc {
                    id: c.id.clone(),
                    anchor,
                    bam: fnv(&doan),
                },
                doan,
            ));
        }
    }
    Ok(out)
}

/// Dựng (hoặc cập nhật) kho vectơ ở `kho_dir` từ dữ liệu ở `data_root`. Điều nào đoạn văn không
/// đổi thì giữ vectơ cũ; phần còn lại chia cho `luong` luồng, mỗi luồng một phiên mô hình.
pub fn dung(
    data_root: &Path,
    mo_hinh_dir: &Path,
    kho_dir: &Path,
    chi_goc: bool,
    luong: usize,
) -> Result<ThongKe> {
    let can = liet_ke(data_root, chi_goc)?;
    let cu = Kho::doc(kho_dir)?;
    let cu_theo_bam: HashMap<u64, usize> =
        cu.muc.iter().enumerate().map(|(i, m)| (m.bam, i)).collect();
    let mut tk = ThongKe::default();
    let mut vec: Vec<Option<Vec<i8>>> = Vec::with_capacity(can.len());
    let mut thieu: Vec<usize> = Vec::new();
    for (i, (m, _)) in can.iter().enumerate() {
        match cu_theo_bam.get(&m.bam) {
            Some(&j) => {
                vec.push(Some(cu.vec[j * CHIEU..(j + 1) * CHIEU].to_vec()));
                tk.giu += 1;
            }
            None => {
                vec.push(None);
                thieu.push(i);
            }
        }
    }
    eprintln!(
        "Kho vectơ: {} điều, giữ {} vectơ cũ, cần tính {}.",
        can.len(),
        tk.giu,
        thieu.len()
    );
    // Không điều nào mới, không điều nào bỏ: giữ nguyên file (luat-web khỏi phải nạp lại).
    if thieu.is_empty() && cu.muc.len() == can.len() && cu.muc.iter().eq(can.iter().map(|c| &c.0)) {
        tk.tong = cu.len();
        return Ok(tk);
    }
    let ghi = |vec: &[Option<Vec<i8>>]| -> Result<usize> {
        let mut kho = Kho::default();
        for ((m, _), v) in can.iter().zip(vec) {
            if let Some(v) = v {
                kho.muc.push(m.clone());
                kho.vec.extend_from_slice(v);
            }
        }
        kho.ghi(kho_dir)?;
        Ok(kho.len())
    };
    if !thieu.is_empty() {
        let luong = luong.clamp(1, thieu.len());
        // Nạp thử một lần ở luồng chính để báo lỗi rõ (thiếu file, thiếu thư viện) trước khi chia việc.
        drop(MoHinh::mo(mo_hinh_dir, 1)?);
        let tiep = std::sync::atomic::AtomicUsize::new(0);
        let (gui, nhan) = std::sync::mpsc::channel::<(usize, Result<Vec<i8>>)>();
        let t0 = std::time::Instant::now();
        std::thread::scope(|s| -> Result<()> {
            for _ in 0..luong {
                let gui = gui.clone();
                let (tiep, thieu, can) = (&tiep, &thieu, &can);
                s.spawn(move || {
                    let mh = match MoHinh::mo(mo_hinh_dir, 1) {
                        Ok(mh) => mh,
                        Err(e) => {
                            eprintln!("  x không nạp được mô hình ở một luồng: {e:#}");
                            return;
                        }
                    };
                    loop {
                        let k = tiep.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&i) = thieu.get(k) else { break };
                        let r = mh.nhung_doan(&can[i].1).map(|v| luong_tu(&v));
                        if gui.send((i, r)).is_err() {
                            break;
                        }
                    }
                });
            }
            drop(gui);
            let mut xong = 0usize;
            for (i, r) in nhan {
                match r {
                    Ok(v) => {
                        vec[i] = Some(v);
                        tk.moi += 1;
                    }
                    Err(e) => {
                        tk.loi += 1;
                        if tk.loi <= 5 {
                            eprintln!("  x {} {}: {e:#}", can[i].0.id, can[i].0.anchor);
                        }
                    }
                }
                xong += 1;
                if xong.is_multiple_of(2000) {
                    eprintln!(
                        "  {xong}/{} điều, {:.0} điều/giây",
                        thieu.len(),
                        xong as f32 / t0.elapsed().as_secs_f32()
                    );
                }
                // Lưu dần: bị ngắt thì lần chạy sau dùng lại phần đã tính.
                if xong.is_multiple_of(20000) {
                    ghi(&vec)?;
                }
            }
            Ok(())
        })?;
    }
    tk.tong = ghi(&vec)?;
    Ok(tk)
}

/// Lệnh `luat nhung` và `luat-web --nhung`: dựng (hoặc cập nhật) kho vectơ rồi in kết quả.
/// `mo_hinh` mặc định `<data>/mo-hinh`, `index` mặc định thư mục chỉ mục của luat-web.
pub fn chay(
    data_root: &Path,
    mo_hinh: Option<PathBuf>,
    index: Option<PathBuf>,
    chi_goc: bool,
    luong: usize,
) -> Result<()> {
    let mo_hinh = mo_hinh.unwrap_or_else(|| data_root.join(THU_MUC_MO_HINH));
    if !co_mo_hinh(&mo_hinh) {
        bail!(
            "chưa có mô hình ở {} (cần {} và {}; chạy deploy/tai-mo-hinh.sh)",
            mo_hinh.display(),
            FILE_MO_HINH,
            FILE_TACH_TU
        );
    }
    let kho = index
        .unwrap_or_else(|| crate::web::search::default_index_dir(data_root))
        .join(THU_MUC);
    let t = std::time::Instant::now();
    let tk = dung(data_root, &mo_hinh, &kho, chi_goc, luong)?;
    eprintln!(
        "Kho vectơ {}: {} điều (tính mới {}, giữ {}, lỗi {}) sau {:.0} giây.",
        kho.display(),
        tk.tong,
        tk.moi,
        tk.giu,
        tk.loi,
        t.elapsed().as_secs_f32()
    );
    if tk.loi > 0 && tk.moi == 0 {
        bail!("không tính được vectơ nào");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kho_mau() -> Kho {
        let mut kho = Kho::default();
        for (i, huong) in [0usize, 1, 2].into_iter().enumerate() {
            let mut v = vec![0f32; CHIEU];
            v[huong] = 1.0;
            kho.muc.push(Muc {
                id: format!("vb-{i}"),
                anchor: format!("dieu-{}", i + 1),
                bam: i as u64 + 7,
            });
            kho.vec.extend(luong_tu(&v));
        }
        kho
    }

    #[test]
    fn gan_nhat_dung_thu_tu() {
        let kho = kho_mau();
        let mut q = vec![0f32; CHIEU];
        q[1] = 0.9;
        q[2] = 0.4;
        let r = kho.gan(&q, 2);
        assert_eq!(r.iter().map(|x| x.0).collect::<Vec<_>>(), [1, 2]);
        assert!(r[0].1 > 0.85 && r[0].1 <= 1.0, "{r:?}");
        assert!(kho.gan(&q, 10).len() == 3);
        assert!(kho.gan(&q[..3], 2).is_empty());
    }

    #[test]
    fn ghi_roi_doc_lai() {
        let dir = std::env::temp_dir().join(format!("luat-nghia-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert!(Kho::doc(&dir).unwrap().is_empty());
        let kho = kho_mau();
        kho.ghi(&dir).unwrap();
        let lai = Kho::doc(&dir).unwrap();
        assert_eq!(lai.muc, kho.muc);
        assert_eq!(lai.vec, kho.vec);
        // Kho ghi bộ ba mô hình, revision, pooling; kho cũ thiếu hai khóa sau vẫn đọc được, kho
        // của revision khác thì bỏ.
        let dau_file = dir.join("kho.json");
        let mut dau: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&dau_file).unwrap()).unwrap();
        assert_eq!(dau["revision"], REVISION);
        assert_eq!(dau["pooling"], POOLING);
        let goc = dau.clone();
        dau.as_object_mut().unwrap().remove("revision");
        dau.as_object_mut().unwrap().remove("pooling");
        fs::write(&dau_file, dau.to_string()).unwrap();
        assert_eq!(Kho::doc(&dir).unwrap().len(), kho.len());
        dau["revision"] = "khac".into();
        fs::write(&dau_file, dau.to_string()).unwrap();
        assert!(Kho::doc(&dir).unwrap().is_empty());
        fs::write(&dau_file, goc.to_string()).unwrap();
        assert_eq!(Kho::doc(&dir).unwrap().len(), kho.len());
        // File lệch nhau thì coi như chưa có kho.
        fs::write(dir.join("vec.i8"), [0u8; 10]).unwrap();
        assert!(Kho::doc(&dir).unwrap().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn doan_van_cua_dieu() {
        let d: VanBan = serde_json::from_value(serde_json::json!({
            "id": "x", "so_ky_hieu": "41/2024/QH15", "loai": "Luật", "co_quan": "Quốc hội",
            "trich_yeu": "Luật Bảo hiểm xã hội",
            "nguon": {"ten": "t", "url": "u", "fetched_at": "2026-01-01T00:00:00Z",
                      "page_sha256": "", "files": []},
            "kb_path": "k", "so_dieu": 2,
            "cau_truc": [
                {"kind": "chuong", "so": "V", "tieu_de": "BẢO HIỂM XÃ HỘI BẮT BUỘC"},
                {"kind": "muc", "so": "4", "tieu_de": "Chế độ hưu trí"},
                {"kind": "dieu", "so": "66", "tieu_de": "Mức lương hưu hằng tháng",
                 "noi_dung": ["1. Mức lương hưu hằng tháng của đối tượng đủ điều kiện được tính như sau:"]},
                {"kind": "dieu", "so": "67", "noi_dung": ["ngắn"]}
            ]
        }))
        .unwrap();
        let ds = cac_doan(&d, "Luật", "Luật Bảo hiểm xã hội");
        assert_eq!(ds.len(), 1);
        assert_eq!(ds[0].0, "dieu-66");
        assert!(
            ds[0].1.starts_with(
                "Luật Bảo hiểm xã hội. Chế độ hưu trí. Điều 66. Mức lương hưu hằng tháng. 1. Mức"
            ),
            "{}",
            ds[0].1
        );
        // Tên văn bản chưa có loại ở đầu thì thêm loại.
        let ds = cac_doan(&d, "Nghị định", "quy định chi tiết");
        assert!(ds[0].1.starts_with("Nghị định quy định chi tiết. "));
    }
}
