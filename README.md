# Nhánh dữ liệu tạm của QLaw

Nhánh này không có mã nguồn. Nó chỉ chở hai file lớn, cắt thành các phần dưới 50 MB, để workflow
`release` của nhánh `main` ghép lại và đưa lên GitHub Releases (xem `deploy/phat-hanh-du-lieu.sh`
và `deploy/goi-nen.txt` trên `main`):

- `luat-du-lieu-goi.tar.gz.phan-NN`: gói Thông tư, Quyết định (11.891 văn bản, NGUON 682f86ae15a0)
- `luat-kho-vecto.tar.phan-NN`: kho vectơ tìm theo nghĩa (341.330 điều)

Ghép: `cat <tên>.phan-* > <tên>`, rồi so SHA-256 ghi trong `deploy/goi-nen.txt`.
Khi bản phát hành đã có hai file thì xóa nhánh này. Không merge nhánh này vào `main`.
