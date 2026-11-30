# RustE

[English](../../README.md) · [Ngôn ngữ khác](../../README.md#languages)

RustE là môi trường chạy tác tử AI có khả năng dùng công cụ, được viết bằng Rust và ưu tiên chạy cục bộ. Bạn có thể chạy tác tử từ dòng lệnh, hoặc dùng SDK để tích hợp bộ máy này vào ứng dụng Rust và tự chọn công cụ cũng như cách lưu dữ liệu.

## Bạn có thể làm gì?

- Chọn thư mục làm việc, chỉ dẫn hệ thống, địa chỉ máy chủ mô hình và các công cụ được phép dùng trong một cấu hình. Kiểm tra và phê duyệt quyền trong terminal. Sau đó có thể dùng lại cấu hình để chạy tương tác hoặc chạy tự động mà không cần terminal.
- Cho tác tử liệt kê, đọc và tìm kiếm tệp trong dự án. Nếu cấp quyền ghi, nhật ký vùng làm việc cho phép hoàn tác những thay đổi được hỗ trợ.
- Thêm công cụ MCP cục bộ có quyền truy cập hệ thống tệp được cách ly. Kết nối trực tiếp ra mạng cần được cho phép rõ ràng. Siêu dữ liệu kết nối được ghi vào báo cáo riêng tư. Khởi động, kiểm tra cấu hình và phê duyệt đều chạy được khi không có mạng.

## Bắt đầu trên Linux

Tải gói Linux x86-64 và tệp `SHA256SUMS` trên [trang phát hành GitHub](https://github.com/KertarTheDev/RustE/releases). Tệp thực thi v0.1.0 cần glibc 2.39 trở lên và nhân Linux có `openat2` cùng procfs. Các công cụ tích hợp chạy được mà không cần Bubblewrap hay slirp4netns.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

Trong `ruste.toml`, đặt địa chỉ máy chủ suy luận tương thích OpenAI ở `model.base_url` và tên mô hình ở `model.model`. Nếu máy chủ chạy trên máy của bạn, có thể dùng địa chỉ như `http://127.0.0.1:8080/v1`. Đặt biến môi trường `RUSTE_API_KEY` nếu máy chủ yêu cầu khóa API. Viết chỉ dẫn cho tác tử trong `SYSTEM.md`.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Kiểm tra và phê duyệt cấu hình khi được hỏi, rồi nhập nhiệm vụ đầu tiên. [Hướng dẫn bằng tiếng Anh](../user.md) trình bày cách chạy không cần terminal, hoàn tác thay đổi và chuẩn bị phần mở rộng MCP.

## Tích hợp vào ứng dụng Rust

SDK ngoại tuyến gồm các thư viện, bộ phụ thuộc đã khóa phiên bản và một ứng dụng mẫu độc lập. Giải nén SDK và dùng Rust 1.89 trở lên để chạy ví dụ phản hồi lại văn bản đầu vào. Ví dụ này chạy được mà không cần máy chủ mô hình.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Hướng dẫn tích hợp](../embedding.md) · [Cấu hình](../configuration.md) · [Quy trình phát hành](../release.md)

## Dự án và hỗ trợ

RustE phát hành theo giấy phép MIT. Các thành phần có nguồn gốc từ Pi giữ thông báo bản quyền và dẫn chiếu mã nguồn. Các phần phụ thuộc của bên thứ ba áp dụng giấy phép riêng.

[Nhật ký thay đổi](../../CHANGELOG.md) · [Đóng góp](../../CONTRIBUTING.md) · [Quy tắc ứng xử](../../CODE_OF_CONDUCT.md) · [Báo cáo lỗ hổng](../../SECURITY.md) · [Giấy phép](../../LICENSE) · [Nguồn và ghi công](../attribution.md)
