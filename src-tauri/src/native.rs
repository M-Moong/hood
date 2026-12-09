//! e2e 빌드 전용 네이티브 창 처리. 기본·배포 빌드에는 컴파일되지 않는다.

/// 창은 보이지만(웹뷰가 계속 그려지고 `visibilityState`가 visible) 완전히 투명하고 클릭을 통과시킨다.
/// 모든 창 위에 두어 다른 창이 가린 것으로 치지 않게 하므로 WebKit이 갱신을 멈추지 않는다. 포커스는 가져가지 않는다.
pub fn go_dark(window: &tauri::WebviewWindow) {
    use objc2_app_kit::{NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior};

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
