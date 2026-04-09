// 在栈上分配UTF-16数组
use wdk_sys::UNICODE_STRING;

#[macro_export]
macro_rules! unicode_string {
    ($str:expr) => {{
        let mut buffer: [u16; 128] = [0; 128];
        let mut len = 0;
        for (i, c) in $str.encode_utf16().enumerate() {
            buffer[i] = c;
            len = i + 1;
        }
        UNICODE_STRING {
            Length: (len * 2) as u16,
            MaximumLength: (128 * 2) as u16,
            Buffer: buffer.as_mut_ptr(),
        }
    }};
}
