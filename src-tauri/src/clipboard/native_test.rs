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
            let item = capture(listener, GetClipboardSequenceNumber(), true, true)
                .unwrap()
                .expect("capture");
            assert!(item.body.as_ref() == &value);
            publish(listener, &item.body).unwrap();
            assert!(capture(listener, GetClipboardSequenceNumber(), true, true)
                .unwrap()
                .is_none());
        }
        let put = |data: &[(u32, &[u8])]| {
            let _guard = open(sender).unwrap();
            assert_ne!(EmptyClipboard(), 0);
            for (id, bytes) in data {
                Block::alloc(bytes).unwrap().set(*id).unwrap();
            }
        };
        let image = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            52,
            24,
            image::Rgb([91, 51, 218]),
        ));
        let encoded = png(&image).unwrap();
        let mut bmp = Cursor::new(Vec::new());
        image.write_to(&mut bmp, ImageFormat::Bmp).unwrap();
        let dib = &bmp.get_ref()[14..];
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("icons")
            .join("icon.png");
        let mut drop_files = vec![0u8; 20];
        drop_files[0] = 20;
        drop_files[16] = 1;
        drop_files.extend(
            wide(path.to_str().unwrap())
                .into_iter()
                .chain([0])
                .flat_map(u16::to_le_bytes),
        );
        for formats in [
            vec![(format("image/png"), encoded.as_slice())],
            vec![(DIB, dib)],
            vec![(format("PNG"), b"invalid".as_slice()), (DIB, dib)],
            vec![(HDROP, drop_files.as_slice())],
        ] {
            put(&formats);
            let seq = GetClipboardSequenceNumber();
            assert!(capture(listener, seq, false, true).unwrap().is_none());
            let item = capture(listener, seq, true, true).unwrap().unwrap();
            assert_eq!(item.kind, "image");
            assert!(item.preview.starts_with("data:image/png;base64,"));
            if formats[0].0 != HDROP {
                assert_eq!(item.dimensions, Some((52, 24)));
                let Body::Image(data) = item.body.as_ref() else {
                    panic!()
                };
                assert_eq!(
                    decode(data, ImageFormat::Png).unwrap().to_rgb8(),
                    image.to_rgb8()
                );
            }
            publish(listener, &item.body).unwrap();
            assert_eq!(
                capture(sender, GetClipboardSequenceNumber(), true, true)
                    .unwrap()
                    .unwrap()
                    .dimensions,
                item.dimensions
            );
        }
        put(&[
            (format("PNG"), &encoded),
            (format("CanIncludeInClipboardHistory"), &[0; 4]),
        ]);
        assert!(capture(listener, GetClipboardSequenceNumber(), true, false)
            .unwrap()
            .is_none());
        publish(sender, &Body::Text("123456".into())).unwrap();
        assert!(capture(listener, GetClipboardSequenceNumber(), true, true)
            .unwrap()
            .is_none());
        let _guard = open(sender).unwrap();
        Block::alloc(&[0; 4])
            .unwrap()
            .set(format("CanIncludeInClipboardHistory"))
            .unwrap();
        drop(_guard);
        assert!(capture(listener, GetClipboardSequenceNumber(), true, false)
            .unwrap()
            .is_none());
        RemoveClipboardFormatListener(listener);
        DestroyWindow(sender);
        DestroyWindow(listener);
    }
}
