//! Hàng chờ cho việc nặng (khối "AI chọn") và cửa giới hạn số lượt chạy cùng lúc.
//!
//! `HangCho` có một luồng riêng làm lần lượt từng việc, nên việc nặng không chiếm luồng của trang
//! tìm và trang văn bản. Mỗi việc gọi bằng khóa (câu hỏi + bộ lọc): tải lại trang thì về đúng chỗ
//! cũ, nhiều người hỏi cùng một câu thì chỉ làm một lần. Người hỏi không giữ kết nối suốt lúc chờ:
//! trình duyệt hỏi lại đều đặn, khóa nào lâu không ai hỏi thì bị gỡ khỏi hàng.

use std::collections::{HashMap, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore};

/// Việc của hàng chờ.
pub type Viec<T> = Box<dyn FnOnce() -> anyhow::Result<T> + Send>;

/// Các mức giới hạn của hàng chờ.
#[derive(Debug, Clone, Copy)]
pub struct Muc {
    /// Số việc chờ tối đa, không tính việc đang chạy.
    pub cho: usize,
    /// Số kết quả nhớ lại; quá thì bỏ kết quả lâu không dùng nhất.
    pub nho: usize,
    /// Việc đang chờ mà chừng này thời gian không ai hỏi lại thì bỏ.
    pub bo_sau: Duration,
    /// Việc lỗi được nhớ chừng này thời gian (người đang chờ biết là lỗi), sau đó hỏi lại thì làm lại.
    pub nho_loi: Duration,
}

/// Kết quả này chỉ là tạm (nhớ như một việc lỗi: hết `Muc::nho_loi` thì hỏi lại sẽ làm lại).
pub type LaTam<T> = fn(&T) -> bool;

/// Trạng thái của một khóa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrangThai<T> {
    Xong(T),
    Loi,
    DangChay,
    /// Còn chừng này việc phải xong trước (kể cả việc đang chạy).
    Cho(usize),
    /// Hàng đã đầy, việc chưa được nhận.
    Day,
}

struct Dong<T> {
    khoa: String,
    viec: Viec<T>,
    hoi: Instant,
}

struct Xong<T> {
    /// `None` = việc lỗi.
    kq: Option<T>,
    luc: Instant,
    /// Thứ tự lần dùng gần nhất.
    dung: u64,
}

struct Trong<T> {
    cho: VecDeque<Dong<T>>,
    chay: Option<String>,
    xong: HashMap<String, Xong<T>>,
    dem: u64,
    dung: bool,
}

struct Chung<T> {
    muc: Muc,
    la_tam: LaTam<T>,
    trong: Mutex<Trong<T>>,
    co_viec: Condvar,
    vua_xong: Notify,
}

impl<T> Chung<T> {
    fn khoa(&self) -> MutexGuard<'_, Trong<T>> {
        // Không có đoạn nào trong khóa để lại dữ liệu dở dang, nên khóa "hỏng" vẫn dùng được.
        self.trong.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl<T> Trong<T> {
    fn bo_viec_khong_ai_cho(&mut self, sau: Duration) {
        self.cho.retain(|d| d.hoi.elapsed() <= sau);
    }
}

pub struct HangCho<T> {
    chung: Arc<Chung<T>>,
}

impl<T: Clone + Send + 'static> HangCho<T> {
    /// Tạo hàng chờ và luồng làm việc của nó (`ten` = tên luồng).
    pub fn mo(ten: &str, muc: Muc) -> std::io::Result<Self> {
        Self::mo_voi(ten, muc, |_| false)
    }

    /// Như `mo`; kết quả mà `la_tam` nhận là tạm thì chỉ nhớ `Muc::nho_loi`.
    pub fn mo_voi(ten: &str, muc: Muc, la_tam: LaTam<T>) -> std::io::Result<Self> {
        let chung = Arc::new(Chung {
            muc,
            la_tam,
            trong: Mutex::new(Trong {
                cho: VecDeque::new(),
                chay: None,
                xong: HashMap::new(),
                dem: 0,
                dung: false,
            }),
            co_viec: Condvar::new(),
            vua_xong: Notify::new(),
        });
        let c = chung.clone();
        std::thread::Builder::new()
            .name(ten.to_string())
            .spawn(move || lam(&c))?;
        Ok(HangCho { chung })
    }

    /// Hỏi trạng thái của `khoa`; chưa có thì xếp việc do `tao` dựng vào cuối hàng.
    pub fn hoi(&self, khoa: &str, tao: impl FnOnce() -> Viec<T>) -> TrangThai<T> {
        let mut t = self.chung.khoa();
        let muc = self.chung.muc;
        t.dem += 1;
        let dem = t.dem;
        if let Some(x) = t.xong.get_mut(khoa) {
            match &x.kq {
                Some(kq) if !(self.chung.la_tam)(kq) || x.luc.elapsed() <= muc.nho_loi => {
                    x.dung = dem;
                    return TrangThai::Xong(kq.clone());
                }
                None if x.luc.elapsed() <= muc.nho_loi => return TrangThai::Loi,
                _ => {
                    t.xong.remove(khoa);
                }
            }
        }
        if t.chay.as_deref() == Some(khoa) {
            return TrangThai::DangChay;
        }
        if let Some(d) = t.cho.iter_mut().find(|d| d.khoa == khoa) {
            d.hoi = Instant::now();
        }
        t.bo_viec_khong_ai_cho(muc.bo_sau);
        let truoc = usize::from(t.chay.is_some());
        if let Some(i) = t.cho.iter().position(|d| d.khoa == khoa) {
            return TrangThai::Cho(i + truoc);
        }
        if t.dung || t.cho.len() >= muc.cho {
            return TrangThai::Day;
        }
        t.cho.push_back(Dong {
            khoa: khoa.to_string(),
            viec: tao(),
            hoi: Instant::now(),
        });
        let vi_tri = t.cho.len() - 1 + truoc;
        drop(t);
        self.chung.co_viec.notify_all();
        TrangThai::Cho(vi_tri)
    }

    /// Như `hoi`, nhưng chờ một lúc cho việc xong rồi mới trả lời: tối đa `lau` khi sắp tới lượt
    /// hoặc đang chạy, tối đa `lau_xep` khi còn việc khác đứng trước (để báo số thứ tự sớm).
    pub async fn doi(
        &self,
        khoa: &str,
        lau: Duration,
        lau_xep: Duration,
        tao: impl Fn() -> Viec<T>,
    ) -> TrangThai<T> {
        let tu = tokio::time::Instant::now();
        loop {
            // Đăng ký nghe trước khi hỏi, để việc xong giữa hai bước không bị lỡ.
            let nghe = self.chung.vua_xong.notified();
            tokio::pin!(nghe);
            nghe.as_mut().enable();
            let tt = self.hoi(khoa, &tao);
            let lau = match tt {
                TrangThai::DangChay | TrangThai::Cho(0) => lau,
                TrangThai::Cho(_) => lau_xep,
                _ => return tt,
            };
            if tokio::time::timeout_at(tu + lau, nghe).await.is_err() {
                return self.hoi(khoa, &tao);
            }
        }
    }

    /// Kết quả đang nhớ của `khoa` (kết quả tạm thì chỉ khi chưa quá hạn), không xếp việc mới.
    pub fn xem(&self, khoa: &str) -> Option<T> {
        let mut t = self.chung.khoa();
        t.dem += 1;
        let dem = t.dem;
        let x = t.xong.get_mut(khoa)?;
        let kq = x.kq.as_ref()?;
        if (self.chung.la_tam)(kq) && x.luc.elapsed() > self.chung.muc.nho_loi {
            return None;
        }
        x.dung = dem;
        Some(kq.clone())
    }

    /// Hàng đã từng làm xong `khoa` và còn nhớ, kể cả kết quả tạm đã quá hạn.
    pub fn da_lam(&self, khoa: &str) -> bool {
        let t = self.chung.khoa();
        t.xong.get(khoa).is_some_and(|x| x.kq.is_some())
    }

    /// Không có việc nào đang chạy hay đứng chờ.
    pub fn ranh(&self) -> bool {
        let t = self.chung.khoa();
        t.chay.is_none() && t.cho.is_empty()
    }

    /// Đang dừng, không nhận việc nữa.
    pub fn da_dung(&self) -> bool {
        self.chung.khoa().dung
    }

    /// Số việc đang đứng chờ, không tính việc đang chạy.
    pub fn so_cho(&self) -> usize {
        self.chung.khoa().cho.len()
    }

    /// Ngừng nhận việc, bỏ các việc đang chờ, đợi việc đang chạy xong (tối đa `lau`).
    pub fn dung(&self, lau: Duration) {
        let mut t = self.chung.khoa();
        t.dung = true;
        t.cho.clear();
        self.chung.co_viec.notify_all();
        let _ = self
            .chung
            .co_viec
            .wait_timeout_while(t, lau, |t| t.chay.is_some());
    }
}

impl<T> Drop for HangCho<T> {
    fn drop(&mut self) {
        let mut t = self.chung.khoa();
        t.dung = true;
        t.cho.clear();
        drop(t);
        self.chung.co_viec.notify_all();
    }
}

/// Vòng làm việc của luồng riêng.
fn lam<T: Clone>(c: &Chung<T>) {
    loop {
        let mut t = c.khoa();
        let d = loop {
            if t.dung {
                return;
            }
            t.bo_viec_khong_ai_cho(c.muc.bo_sau);
            if let Some(d) = t.cho.pop_front() {
                break d;
            }
            t = c.co_viec.wait(t).unwrap_or_else(|e| e.into_inner());
        };
        t.chay = Some(d.khoa.clone());
        drop(t);
        let viec = d.viec;
        let kq = match catch_unwind(AssertUnwindSafe(viec)) {
            Ok(Ok(kq)) => Some(kq),
            Ok(Err(e)) => {
                eprintln!("Việc trong hàng chờ lỗi: {e:#}");
                None
            }
            Err(_) => {
                eprintln!("Việc trong hàng chờ dừng đột ngột (panic).");
                None
            }
        };
        let mut t = c.khoa();
        t.chay = None;
        t.dem += 1;
        let dung = t.dem;
        while t.xong.len() >= c.muc.nho.max(1) {
            let Some(cu) = t
                .xong
                .iter()
                .min_by_key(|(_, x)| x.dung)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            t.xong.remove(&cu);
        }
        t.xong.insert(
            d.khoa,
            Xong {
                kq,
                luc: Instant::now(),
                dung,
            },
        );
        drop(t);
        c.vua_xong.notify_waiters();
        c.co_viec.notify_all();
    }
}

/// Cửa giới hạn số lượt chạy cùng lúc của một loại trang; lượt tới sau đứng chờ, quá đông hoặc
/// chờ quá lâu thì không cho vào (trang báo đang đông).
pub struct Cua {
    luot: Arc<Semaphore>,
    dang_cho: AtomicUsize,
    cho_toi_da: usize,
    lau: Duration,
}

/// Bớt số người chờ kể cả khi trình duyệt bỏ đi giữa chừng (future bị hủy).
struct DangCho<'a>(&'a AtomicUsize);

impl Drop for DangCho<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Cua {
    pub fn moi(cung_luc: usize, cho_toi_da: usize, lau: Duration) -> Self {
        Cua {
            luot: Arc::new(Semaphore::new(cung_luc.max(1))),
            dang_cho: AtomicUsize::new(0),
            cho_toi_da,
            lau,
        }
    }

    /// Xin vào; giữ giấy phép tới khi làm xong.
    pub async fn vao(&self) -> Option<OwnedSemaphorePermit> {
        if let Ok(p) = self.luot.clone().try_acquire_owned() {
            return Some(p);
        }
        let truoc = self.dang_cho.fetch_add(1, Ordering::Relaxed);
        let _bot = DangCho(&self.dang_cho);
        if truoc >= self.cho_toi_da {
            return None;
        }
        tokio::time::timeout(self.lau, self.luot.clone().acquire_owned())
            .await
            .ok()?
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    const LAU: Duration = Duration::from_secs(5);

    fn muc() -> Muc {
        Muc {
            cho: 3,
            nho: 10,
            bo_sau: LAU,
            nho_loi: LAU,
        }
    }

    #[test]
    fn ket_qua_tam_chi_nho_mot_luc() {
        let muc = Muc {
            nho_loi: Duration::from_millis(40),
            ..muc()
        };
        let h = HangCho::mo_voi("thu", muc, |x: &i32| *x < 0).unwrap();
        h.hoi("tam", || Box::new(|| Ok(-1)));
        h.hoi("that", || Box::new(|| Ok(1)));
        assert_eq!(toi_xong(&h, "that"), TrangThai::Xong(1));
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(toi_xong(&h, "that"), TrangThai::Xong(1));
        // Kết quả tạm đã quá hạn: không đưa ra nữa, nhưng vẫn biết là đã làm.
        assert_eq!((h.xem("tam"), h.xem("that")), (None, Some(1)));
        assert!(h.da_lam("tam") && !h.da_lam("la") && h.ranh());
        // Hỏi lại thì làm lại.
        h.hoi("tam", || Box::new(|| Ok(2)));
        assert_eq!(toi_xong(&h, "tam"), TrangThai::Xong(2));
    }

    /// Hỏi tới khi xong hoặc lỗi.
    fn toi_xong(h: &HangCho<i32>, k: &str) -> TrangThai<i32> {
        let het = Instant::now() + LAU;
        loop {
            let t = h.hoi(k, || panic!("không được xếp lại {k}"));
            if matches!(t, TrangThai::Xong(_) | TrangThai::Loi) || Instant::now() > het {
                return t;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    /// Chiếm luồng bằng khóa "giu" tới khi gửi tín hiệu qua đầu gửi trả về.
    fn chiem(h: &HangCho<i32>) -> mpsc::Sender<()> {
        let (mo, doi) = mpsc::channel();
        let (vao, da_vao) = mpsc::channel();
        h.hoi("giu", || {
            Box::new(move || {
                vao.send(()).unwrap();
                doi.recv().unwrap();
                Ok(0)
            })
        });
        da_vao.recv_timeout(LAU).unwrap();
        mo
    }

    #[test]
    fn cau_trung_lam_mot_lan_va_giu_cho() {
        let h = HangCho::mo("thu", muc()).unwrap();
        let mo = chiem(&h);
        assert_eq!(h.hoi("giu", || unreachable!()), TrangThai::DangChay);
        assert_eq!(h.hoi("a", || Box::new(|| Ok(1))), TrangThai::Cho(1));
        assert_eq!(h.hoi("b", || Box::new(|| Ok(2))), TrangThai::Cho(2));
        // Tải lại trang, hoặc người khác hỏi cùng câu: vẫn chỗ cũ, không dựng việc mới.
        assert_eq!(h.hoi("a", || unreachable!()), TrangThai::Cho(1));
        assert_eq!(h.hoi("b", || unreachable!()), TrangThai::Cho(2));
        mo.send(()).unwrap();
        assert_eq!(toi_xong(&h, "b"), TrangThai::Xong(2));
        assert_eq!(toi_xong(&h, "a"), TrangThai::Xong(1));
    }

    #[test]
    fn hang_day_thi_bao_day() {
        let h = HangCho::mo("thu", muc()).unwrap();
        let mo = chiem(&h);
        for k in ["a", "b", "c"] {
            assert!(matches!(h.hoi(k, || Box::new(|| Ok(1))), TrangThai::Cho(_)));
        }
        assert_eq!(h.hoi("d", || unreachable!()), TrangThai::Day);
        mo.send(()).unwrap();
    }

    #[test]
    fn khong_ai_hoi_lai_thi_bo() {
        let h = HangCho::mo(
            "thu",
            Muc {
                bo_sau: Duration::from_millis(30),
                ..muc()
            },
        )
        .unwrap();
        let mo = chiem(&h);
        let (chay, da_chay) = mpsc::channel();
        h.hoi("bo", move || {
            Box::new(move || {
                chay.send(()).unwrap();
                Ok(1)
            })
        });
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(h.hoi("moi", || Box::new(|| Ok(2))), TrangThai::Cho(1));
        mo.send(()).unwrap();
        assert_eq!(toi_xong(&h, "moi"), TrangThai::Xong(2));
        assert!(da_chay.try_recv().is_err(), "việc bỏ dở vẫn chạy");
    }

    #[test]
    fn viec_loi_hay_panic_khong_lam_chet_hang() {
        let h = HangCho::mo(
            "thu",
            Muc {
                nho_loi: Duration::from_millis(300),
                ..muc()
            },
        )
        .unwrap();
        h.hoi("panic", || Box::new(|| panic!("thử")));
        assert_eq!(toi_xong(&h, "panic"), TrangThai::Loi);
        h.hoi("loi", || Box::new(|| anyhow::bail!("thử")));
        assert_eq!(toi_xong(&h, "loi"), TrangThai::Loi);
        std::thread::sleep(Duration::from_millis(350));
        // Hết hạn nhớ lỗi: hỏi lại thì làm lại.
        assert!(matches!(
            h.hoi("loi", || Box::new(|| Ok(7))),
            TrangThai::Cho(_)
        ));
        assert_eq!(toi_xong(&h, "loi"), TrangThai::Xong(7));
    }

    #[test]
    fn nho_co_han_bo_cau_lau_khong_dung() {
        let h = HangCho::mo("thu", Muc { nho: 2, ..muc() }).unwrap();
        for (k, v) in [("a", 1), ("b", 2)] {
            h.hoi(k, || Box::new(move || Ok(v)));
            toi_xong(&h, k);
        }
        // "a" vừa được dùng lại nên "b" bị bỏ khi "c" vào.
        assert_eq!(h.hoi("a", || unreachable!()), TrangThai::Xong(1));
        h.hoi("c", || Box::new(|| Ok(3)));
        assert_eq!(toi_xong(&h, "c"), TrangThai::Xong(3));
        assert_eq!(h.hoi("a", || unreachable!()), TrangThai::Xong(1));
        assert!(matches!(
            h.hoi("b", || Box::new(|| Ok(2))),
            TrangThai::Cho(_)
        ));
    }

    #[test]
    fn dung_doi_viec_dang_chay_va_khong_nhan_them() {
        let h = Arc::new(HangCho::mo("thu", muc()).unwrap());
        let mo = chiem(&h);
        h.hoi("cho", || Box::new(|| Ok(1)));
        let h2 = h.clone();
        let t = std::thread::spawn(move || h2.dung(LAU));
        std::thread::sleep(Duration::from_millis(30));
        assert!(!t.is_finished(), "phải đợi việc đang chạy");
        assert_eq!(h.hoi("moi", || unreachable!()), TrangThai::Day);
        mo.send(()).unwrap();
        t.join().unwrap();
        assert_eq!(h.hoi("giu", || unreachable!()), TrangThai::Xong(0));
    }

    #[tokio::test]
    async fn doi_tra_loi_ngay_khi_xong_va_het_gio_thi_bao_cho() {
        let h = HangCho::mo("thu", muc()).unwrap();
        let mo = chiem(&h);
        let tt = h
            .doi("a", LAU, Duration::from_millis(30), || Box::new(|| Ok(1)))
            .await;
        assert_eq!(tt, TrangThai::Cho(1));
        mo.send(()).unwrap();
        assert_eq!(
            h.doi("a", LAU, LAU, || Box::new(|| Ok(1))).await,
            TrangThai::Xong(1)
        );
    }

    #[tokio::test]
    async fn cua_gioi_han_so_luot() {
        let c = Arc::new(Cua::moi(1, 1, Duration::from_millis(50)));
        let p = c.vao().await.unwrap();
        // Một người chờ được nhận, chờ quá lâu thì thôi.
        let c2 = c.clone();
        let cho = tokio::spawn(async move { c2.vao().await.is_some() });
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert!(c.vao().await.is_none(), "quá số người chờ");
        assert!(!cho.await.unwrap());
        // Trả giấy phép thì người chờ vào được.
        let c2 = c.clone();
        let cho = tokio::spawn(async move { c2.vao().await.is_some() });
        tokio::time::sleep(Duration::from_millis(10)).await;
        drop(p);
        assert!(cho.await.unwrap());
        assert_eq!(c.dang_cho.load(Ordering::Relaxed), 0);
    }
}
