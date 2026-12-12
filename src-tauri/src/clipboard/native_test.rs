//! Each window station has a private clipboard. Never write test data to WinSta0.
use super::*;
use std::{
    process::Command,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{System::StationsAndDesktops::*, UI::WindowsAndMessaging::*};

#[test]
#[ignore = "Requires permission to create an isolated Windows window station"]
fn isolated_clipboard() {
    const CHILD: &str = "LAYER_CLIPBOARD_TEST_PROCESS";
    if std::env::var_os(CHILD).is_none() {
        let status = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "clipboard::native_test::isolated_clipboard",
                "--ignored",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    unsafe {
        let old = GetProcessWindowStation();
        let name = wide(&format!("LayerTest-{}", std::process::id()));
        let station = CreateWindowStationW(name.as_ptr(), 1, GENERIC_ALL, null());
        assert!(!station.is_null() && station != old);
        assert_ne!(SetProcessWindowStation(station), 0);
        let desktop = CreateDesktopW(
            wide("Private").as_ptr(),
            null(),
            null(),
            0,
            GENERIC_ALL,
            null(),
        );
        assert!(!desktop.is_null() && SetThreadDesktop(desktop) != 0);
        assert_eq!(GetProcessWindowStation(), station);
        assert_ne!(GetProcessWindowStation(), old);
        let make = || {
            CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                null_mut(),
                null(),
            )
        };
        let sender = make();
        let listener = make();
        assert!(!sender.is_null() && !listener.is_null() && sender != listener);
        assert_ne!(AddClipboardFormatListener(listener), 0);
        let text = Body::Text("甲乙 123 AbC\r\n#Code".into());
        let img = DynamicImage::new_rgba8(16, 16);
        for value in [text, Body::Image(png(&img).unwrap())] {
            publish(sender, &value).unwrap();
            let mut msg = MSG::default();
            assert_ne!(
                PeekMessageW(
                    &mut msg,
                    listener,
                    WM_CLIPBOARDUPDATE,
                    WM_CLIPBOARDUPDATE,
                    PM_REMOVE
                ),
                0
            );
            let item =
                capture(listener, GetClipboardSequenceNumber(), true, true).expect("capture");
            assert!(item.body.as_ref() == &value);
            publish(listener, &item.body).unwrap();
            assert!(capture(listener, GetClipboardSequenceNumber(), true, true).is_none());
        }
        publish(sender, &Body::Text("123456".into())).unwrap();
        assert!(capture(listener, GetClipboardSequenceNumber(), true, true).is_none());
        let _guard = open(sender).unwrap();
        Block::alloc(&[0; 4])
            .unwrap()
            .set(format("CanIncludeInClipboardHistory"))
            .unwrap();
        drop(_guard);
        assert!(capture(listener, GetClipboardSequenceNumber(), true, false).is_none());
        RemoveClipboardFormatListener(listener);
        DestroyWindow(sender);
        DestroyWindow(listener);
    }
}
