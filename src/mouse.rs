/// 現在のカーソル位置で左クリック（ダウン＋アップ）を送信する。
/// Windows 以外の環境では何もしない。
pub fn left_click() {
    #[cfg(target_os = "windows")]
    {
        use std::mem;
        use winapi::um::winuser::{
            SendInput, INPUT, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
        };

        unsafe {
            let mut inputs: [INPUT; 2] = mem::zeroed();

            inputs[0].type_ = INPUT_MOUSE;
            inputs[0].u.mi_mut().dwFlags = MOUSEEVENTF_LEFTDOWN;

            inputs[1].type_ = INPUT_MOUSE;
            inputs[1].u.mi_mut().dwFlags = MOUSEEVENTF_LEFTUP;

            SendInput(2, inputs.as_mut_ptr(), mem::size_of::<INPUT>() as i32);
        }
    }
}
