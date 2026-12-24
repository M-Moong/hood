//! e2e 빌드 전용 네이티브 창 처리. 기본·배포 빌드에는 컴파일되지 않는다.

/// 창은 보이지만(웹뷰가 계속 그려지고 `visibilityState`가 visible) 완전히 투명하고 클릭을 통과시킨다.
/// 모든 창 위에 두어 다른 창이 가린 것으로 치지 않게 하므로 WebKit이 갱신을 멈추지 않는다. 포커스는 가져가지 않는다.
pub fn go_dark(window: &tauri::WebviewWindow) {
    use objc2::{msg_send, runtime::AnyObject};
    use objc2_app_kit::{NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior};
    use objc2_foundation::{NSNumber, NSString};

    // macOS가 투명한 창의 웹 프로세스를 억제하면 타이머가 1초 간격이 되어 터미널 연출이 몇 배 느려진다.
    // shortcut: WebKit 비공개 설정 키. 새 macOS에서 키가 없어지면 e2e 앱이 시작할 때 죽는다.
    let _ = window.with_webview(|webview| {
        let view = webview.inner() as *mut AnyObject;
        // with_webview는 메인 스레드에서 살아 있는 WKWebView를 넘긴다.
        unsafe {
            let config: *mut AnyObject = msg_send![view, configuration];
            let prefs: *mut AnyObject = msg_send![config, preferences];
            let off = NSNumber::numberWithBool(false);
            for key in [
                "pageVisibilityBasedProcessSuppressionEnabled",
                "hiddenPageDOMTimerThrottlingEnabled",
            ] {
                let key = NSString::from_str(key);
                let _: () = msg_send![prefs, setValue: &*off, forKey: &*key];
            }
        }
    });

    let Ok(ptr) = window.ns_window() else {
        return;
    };
    // setup에서(메인 스레드) Tauri가 만든 창의 NSWindow 포인터다.
    let ns_window: &NSWindow = unsafe { &*(ptr as *const NSWindow) };
    ns_window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary,
    );
    ns_window.setLevel(NSStatusWindowLevel);
    ns_window.setAlphaValue(0.0);
    ns_window.setIgnoresMouseEvents(true);
}
