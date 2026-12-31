//! The window: one page, real buttons that are painted by draw.rs, and the messages from the background.
//! The state is never borrowed while Windows is called, because Windows may call back right away.
use crate::app::{Action, App, Cmd, Event, Job, Page};
use crate::draw::{self, ButtonState, Layout};
use crate::jobs::{self, Context};
use crate::sys;
use crate::texts::T;
use gpu_unlock::model::{self, VERSION_TAG};
use gpu_unlock::win32::to_wide_null;
use std::cell::RefCell;
use std::mem::Discriminant;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_NOFOCUSRECT, ODS_SELECTED};
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus, VK_ESCAPE, VK_RETURN};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASS: &str = "UniversalGpuUnlock";
const STYLE: u32 = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
const EVENT: u32 = WM_APP + 1;
const FIRST_ID: usize = 100;
const TIMER_BAR: usize = 1;
const TIMER_HOVER: usize = 2;
const TIMER_STICKS: usize = 3;
const TIMER_GUARD: usize = 4;

struct Ui {
    app: App,
    layout: Layout,
    scale: f32,
    /// The window only grows, so that it does not jump with every page.
    height: i32,
    buttons: Vec<HWND>,
    names: Vec<String>,
    hot: HWND,
    focus: HWND,
    page: Option<Discriminant<Page>>,
    tick: u32,
    /// The window must stay open until this work is done.
    critical: bool,
    searching: bool,
    reading_guard: bool,
    discard_guard: bool,
    brush: HBRUSH,
}

thread_local! {
    static UI: RefCell<Option<Ui>> = const { RefCell::new(None) };
}

/// Nothing happens if the state is in use already.
fn with<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    UI.with(|ui| ui.try_borrow_mut().ok()?.as_mut().map(f))
}

/// Brings a window that is already open to the front.
pub fn show_existing() -> bool {
    let class = to_wide_null(CLASS);
    unsafe {
        let window = FindWindowW(class.as_ptr(), null());
        if window.is_null() {
            return false;
        }
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetForegroundWindow(window);
        true
    }
}

/// `position` is the place of the window that has started this one.
pub fn run(app: App, position: Option<(i32, i32)>) {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null());
        let class = to_wide_null(CLASS);
        let brush = CreateSolidBrush(draw::WINDOW);
        let icon = |size: SYSTEM_METRICS_INDEX| {
            LoadImageW(instance, 1 as *const u16, IMAGE_ICON, GetSystemMetrics(size), GetSystemMetrics(size), LR_SHARED)
        };
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(on_message);
        wc.hInstance = instance;
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.hbrBackground = brush;
        wc.hIcon = icon(SM_CXICON);
        wc.hIconSm = icon(SM_CXSMICON);
        wc.lpszClassName = class.as_ptr();
        RegisterClassExW(&wc);

        let title = to_wide_null(&format!("Universal GPU Unlock {VERSION_TAG}"));
        let (x, y) = position.unwrap_or((CW_USEDEFAULT, CW_USEDEFAULT));
        let window = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), STYLE, x, y, 100, 100, null_mut(), null_mut(), instance, null());
        if window.is_null() {
            return;
        }
        let dark = 1i32;
        for attribute in [20, 19] {
            // The older number is for Windows 10 before version 2004.
            if DwmSetWindowAttribute(window, attribute, &dark as *const i32 as *const _, 4) >= 0 {
                break;
            }
        }
        let ui = Ui {
            app,
            layout: Layout::default(),
            scale: 1.0,
            height: 0,
            buttons: Vec::new(),
            names: Vec::new(),
            hot: null_mut(),
            focus: null_mut(),
            page: None,
            tick: 0,
            critical: false,
            searching: false,
            reading_guard: false,
            discard_guard: false,
            brush,
        };
        UI.with(|cell| *cell.borrow_mut() = Some(ui));
        refresh(window);
        if position.is_none() {
            center(window);
        }
        ShowWindow(window, SW_SHOWNORMAL);
        SetForegroundWindow(window);
        start(window, Job::LookAtPc);
        start(window, Job::LookForRelease);
        SetTimer(window, TIMER_GUARD, 15_000, None);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN && on_key(window, &msg) {
                continue;
            }
            if IsDialogMessageW(window, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

/// Enter presses the button with the focus, Esc goes back.
unsafe fn on_key(window: HWND, msg: &MSG) -> bool {
    let repeated = msg.lParam & (1 << 30) != 0;
    if msg.wParam == VK_RETURN as usize {
        let focus = GetFocus();
        if !repeated && GetParent(focus) == window {
            SendMessageW(window, WM_COMMAND, GetDlgCtrlID(focus) as usize, focus as LPARAM);
        }
        return true;
    }
    if msg.wParam == VK_ESCAPE as usize {
        if !repeated {
            press(window, Cmd::Back);
        }
        return true;
    }
    false
}

unsafe fn work_area(window: HWND) -> RECT {
    let mut info: MONITORINFO = std::mem::zeroed();
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info);
    info.rcWork
}

unsafe fn center(window: HWND) {
    let area = work_area(window);
    let mut rect: RECT = std::mem::zeroed();
    GetWindowRect(window, &mut rect);
    let x = area.left + (area.right - area.left - (rect.right - rect.left)) / 2;
    // A little higher than the middle, because the window grows downwards.
    let y = area.top + (area.bottom - area.top - (rect.bottom - rect.top)) / 3;
    SetWindowPos(window, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
}

/// Shows the current state of the app.
unsafe fn refresh(window: HWND) {
    let dpi = GetDpiForWindow(window).max(96);
    let area = work_area(window);
    let mut frame = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    AdjustWindowRectExForDpi(&mut frame, STYLE, 0, 0, dpi);
    let room = area.bottom - area.top - (frame.bottom - frame.top);
    let dc = GetDC(window);
    let Some((places, old_page, page, moving, searching)) = with(|ui| {
        let view = ui.app.view();
        let mut scale = dpi as f32 / 96.0;
        let measure = |scale: f32, height: i32| draw::layout(dc, &view, ui.app.lang, scale, height.max((draw::MIN_HEIGHT * scale) as i32));
        let mut layout = measure(scale, if scale == ui.scale { ui.height } else { 0 });
        // On a small screen everything gets a little smaller instead of being cut off.
        while layout.height > room && scale > 0.6 {
            scale *= (room as f32 / layout.height as f32).clamp(0.9, 0.98);
            layout = measure(scale, 0);
        }
        (ui.scale, ui.height) = (scale, layout.height);
        let places: Vec<_> = layout.buttons.iter().map(|p| (p.rect, p.button.name.clone())).collect();
        ui.layout = layout;
        let page = std::mem::discriminant(&ui.app.page);
        let moving = ui.layout.progress.is_some();
        (places, ui.page.replace(page), page, moving, matches!(ui.app.page, Page::Sticks(_)))
    }) else {
        ReleaseDC(window, dc);
        return;
    };
    ReleaseDC(window, dc);

    let (width, height) = with(|ui| (ui.layout.width, ui.layout.height)).unwrap_or_default();
    resize(window, width + frame.right - frame.left, height + frame.bottom - frame.top, area);
    place_buttons(window, &places);

    let focus = GetFocus();
    let lost = GetParent(focus) != window || IsWindowVisible(focus) == 0;
    if old_page != Some(page) || lost {
        // While something runs there is nothing to press except the links.
        let first = with(|ui| ui.buttons.first().copied()).flatten().filter(|_| !moving && !places.is_empty());
        let target = first.unwrap_or(window);
        with(|ui| ui.focus = first.unwrap_or(null_mut()));
        if GetForegroundWindow() == window || old_page.is_none() {
            SetFocus(target);
        }
    }
    if moving { SetTimer(window, TIMER_BAR, 33, None); } else { KillTimer(window, TIMER_BAR); }
    if searching { SetTimer(window, TIMER_STICKS, 2000, None); } else { KillTimer(window, TIMER_STICKS); }
    RedrawWindow(window, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
}

/// Keeps the window on the screen when it grows.
unsafe fn resize(window: HWND, width: i32, height: i32, area: RECT) {
    let mut rect: RECT = std::mem::zeroed();
    GetWindowRect(window, &mut rect);
    let same = (rect.right - rect.left, rect.bottom - rect.top) == (width, height);
    let y = rect.top.min(area.bottom - height).max(area.top);
    let x = rect.left.min(area.right - width).max(area.left);
    if !same {
        SetWindowPos(window, null_mut(), x, y, width, height, SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

unsafe fn place_buttons(window: HWND, places: &[(draw::Rect, String)]) {
    let class = to_wide_null("BUTTON");
    let (mut buttons, names) = with(|ui| (ui.buttons.clone(), std::mem::take(&mut ui.names))).unwrap_or_default();
    while buttons.len() < places.len() {
        let id = (FIRST_ID + buttons.len()) as HMENU;
        let style = WS_CHILD | WS_TABSTOP | BS_OWNERDRAW as u32;
        buttons.push(CreateWindowExW(0, class.as_ptr(), null(), style, 0, 0, 0, 0, window, id, GetModuleHandleW(null()), null()));
    }
    with(|ui| ui.buttons = buttons.clone());
    for (i, button) in buttons.iter().enumerate() {
        let Some((r, name)) = places.get(i) else {
            ShowWindow(*button, SW_HIDE);
            continue;
        };
        // A screen reader reads this text.
        if names.get(i) != Some(name) {
            SetWindowTextW(*button, to_wide_null(name).as_ptr());
        }
        SetWindowPos(*button, null_mut(), r.x, r.y, r.w, r.h, SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
    with(|ui| ui.names = places.iter().map(|(_, name)| name.clone()).collect());
}

unsafe fn press(window: HWND, cmd: Cmd) {
    let language = matches!(cmd, Cmd::Language(_));
    let Some(action) = with(|ui| ui.app.press(cmd)) else { return };
    if language {
        save_language();
    }
    refresh(window);
    perform(window, action);
}

/// The Dashboard and the boot menu use the same language.
fn save_language() {
    let Some(lang) = with(|ui| ui.app.lang) else { return };
    let folder = model::get_config_dir();
    let mut config = model::load_user_config_for_write(&folder);
    config.ui.language = Some(lang.code().into());
    let _ = model::save_user_config_to(&folder, &config);
}

unsafe fn perform(window: HWND, action: Action) {
    match action {
        Action::None => (),
        Action::Run(job) => start(window, job),
        Action::Elevate(word) => {
            UpdateWindow(window);
            let line: Vec<String> = arguments(window, Some(&word)).iter().map(|a| sys::quote(a)).collect();
            if sys::start_as_admin(window, &line.join(" ")) {
                DestroyWindow(window);
            } else {
                with(|ui| ui.app.stopped());
                refresh(window);
            }
        }
        Action::Open(url) => say(window, (!sys::open_page(&url)).then_some(T::NotOpened)),
        Action::CopyAndOpen(report) => {
            // If there is nothing to paste, the clipboard keeps what the user has in it.
            let problem = if !report.body.is_empty() && !sys::copy_text(window, &report.body) {
                Some(T::CopyFailed)
            } else if sys::open_page(&report.url) {
                None
            } else {
                // The user has to open the page, and then nothing is filled in there.
                Some(if sys::copy_text(window, &report.whole) { T::ReportClosed } else { T::CopyFailed })
            };
            say(window, problem);
        }
        Action::ShowFile(path) => say(window, (!sys::show_file(&path)).then_some(T::NotOpened)),
        Action::Restart { to_stick } => {
            if sys::restart(if to_stick { "/o" } else { "" }) {
                DestroyWindow(window);
            } else {
                receive(window, Event::RestartFailed);
            }
        }
        Action::Close => {
            DestroyWindow(window);
        }
    }
}

/// Shows what did not work.
unsafe fn say(window: HWND, problem: Option<T>) {
    if let Some(problem) = problem {
        with(|ui| ui.app.say(problem));
        refresh(window);
    }
}

/// For the program that goes on in the place of this one.
unsafe fn arguments(window: HWND, word: Option<&str>) -> Vec<String> {
    let mut rect: RECT = std::mem::zeroed();
    GetWindowRect(window, &mut rect);
    let mut args = with(|ui| ui.app.arguments(word)).unwrap_or_default();
    args.extend(["--pos".to_string(), format!("{},{}", rect.left, rect.top)]);
    args
}

unsafe fn refresh_guard(window: HWND) {
    if with(|ui| !ui.reading_guard && ui.app.can_read_guard()) == Some(true) {
        start(window, Job::ReadGuard);
    }
}

unsafe fn start(window: HWND, job: Job) {
    let word = with(|ui| ui.app.word_for(&job)).flatten();
    let arguments = arguments(window, word.as_deref());
    let Some(ctx) = with(|ui| {
        if job == Job::ReadGuard {
            ui.reading_guard = true;
            ui.discard_guard = false;
        } else if ui.reading_guard && (job.is_critical() || job == Job::LookAtPc) {
            ui.discard_guard = true;
        }
        ui.critical |= job.is_critical();
        ui.searching |= job == Job::Sticks;
        Context { lang: ui.app.lang, files: ui.app.files.clone(), arguments }
    }) else {
        return;
    };
    let window = window as usize;
    std::thread::spawn(move || {
        jobs::run(job, &ctx, &|event| {
            let event = Box::into_raw(Box::new(event));
            unsafe {
                if PostMessageW(window as HWND, EVENT, 0, event as LPARAM) == 0 {
                    drop(Box::from_raw(event));
                }
            }
        });
    });
}

unsafe fn receive(window: HWND, event: Event) {
    let is_search = matches!(event, Event::Sticks(_));
    // The search for sticks repeats, so only a change is painted.
    let Some((action, changed)) = with(|ui| {
        match event {
            Event::Guard {active,partial,aspm,background:true} => {
                ui.reading_guard = false;
                if ui.discard_guard || !ui.app.can_read_guard() || ui.app.pc.as_ref().is_some_and(|p|
                    p.guard_partial==partial && p.guard_aspm==aspm && p.switches.contains(&(crate::plan::Switch::Awake,active))) {
                    return (Action::None,false);
                }
            }
            Event::Sticks(_) => ui.searching = false,
            Event::Progress(..) | Event::Files(_) | Event::Release(_) => (),
            _ => ui.critical = false,
        }
        let before = is_search.then(|| ui.app.page.clone());
        let action = ui.app.receive(event);
        (action, before.as_ref() != Some(&ui.app.page))
    }) else {
        return;
    };
    if changed {
        refresh(window);
    }
    perform(window, action);
}

unsafe fn paint_button(item: &DRAWITEMSTRUCT) {
    let index = (item.CtlID as usize).wrapping_sub(FIRST_ID);
    with(|ui| {
        let Some(place) = ui.layout.buttons.get(index) else { return };
        let on = |flag| item.itemState & flag != 0;
        let state = ButtonState { hot: ui.hot == item.hwndItem, down: on(ODS_SELECTED), focus: on(ODS_FOCUS) && !on(ODS_NOFOCUSRECT) };
        draw::buffered(item.hDC, place.rect.w, place.rect.h, |dc| draw::paint_button(dc, place, ui.app.lang, ui.scale, state));
    });
}

unsafe extern "system" fn on_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_COMMAND if l != 0 && (w >> 16) as u32 == BN_CLICKED => {
            let index = (w & 0xffff).wrapping_sub(FIRST_ID);
            let cmd = with(|ui| ui.layout.buttons.get(index).map(|p| p.button.cmd.clone())).flatten();
            if let Some(cmd) = cmd {
                press(window, cmd);
            }
            return 0;
        }
        EVENT => {
            receive(window, *Box::from_raw(l as *mut Event));
            return 0;
        }
        WM_DRAWITEM => {
            paint_button(&*(l as *const DRAWITEMSTRUCT));
            return 1;
        }
        WM_CTLCOLORBTN => {
            if let Some(brush) = with(|ui| ui.brush) {
                return brush as LRESULT;
            }
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(window, &mut paint);
            with(|ui| {
                let l = &ui.layout;
                draw::buffered(dc, l.width, l.height, |dc| draw::paint(dc, l, ui.app.lang, ui.scale, ui.tick));
            });
            EndPaint(window, &paint);
            return 0;
        }
        WM_TIMER if w == TIMER_BAR => {
            let dc = GetDC(window);
            with(|ui| {
                ui.tick = ui.tick.wrapping_add(1) % 100_000;
                draw::paint_progress(dc, &ui.layout, ui.tick);
            });
            ReleaseDC(window, dc);
            return 0;
        }
        WM_TIMER if w == TIMER_GUARD => {
            if IsIconic(window) == 0 { refresh_guard(window); }
            return 0;
        }
        WM_TIMER if w == TIMER_STICKS => {
            if with(|ui| !ui.searching && matches!(ui.app.page, Page::Sticks(_))) == Some(true) {
                start(window, Job::Sticks);
            }
            return 0;
        }
        WM_TIMER if w == TIMER_HOVER => {
            let mut point = POINT { x: 0, y: 0 };
            GetCursorPos(&mut point);
            let below = WindowFromPoint(point);
            set_hot(window, if GetParent(below) == window { below } else { null_mut() });
            return 0;
        }
        WM_SETCURSOR if l as u32 & 0xffff == HTCLIENT => {
            let below = w as HWND;
            let button = below != window;
            set_hot(window, if button { below } else { null_mut() });
            SetCursor(LoadCursorW(null_mut(), if button { IDC_HAND } else { IDC_ARROW }));
            return 1;
        }
        WM_ACTIVATE => {
            if w & 0xffff == WA_INACTIVE as usize {
                let focus = GetFocus();
                if GetParent(focus) == window {
                    with(|ui| ui.focus = focus);
                }
                return 0;
            }
            refresh_guard(window);
        }
        WM_SETFOCUS => {
            let focus = with(|ui| ui.focus).unwrap_or(null_mut());
            if !focus.is_null() && IsWindowVisible(focus) != 0 {
                SetFocus(focus);
            }
            return 0;
        }
        WM_DPICHANGED => {
            let r = &*(l as *const RECT);
            SetWindowPos(window, null_mut(), r.left, r.top, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            refresh(window);
            return 0;
        }
        // A setup or a stick that is only half done would be worse than waiting a moment.
        WM_CLOSE if with(|ui| ui.critical) == Some(true) => {
            FlashWindow(window, 1);
            return 0;
        }
        WM_QUERYENDSESSION if with(|ui| ui.critical) == Some(true) => return 0,
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        _ => (),
    }
    DefWindowProcW(window, message, w, l)
}

unsafe fn set_hot(window: HWND, button: HWND) {
    let Some(old) = with(|ui| std::mem::replace(&mut ui.hot, button)) else { return };
    if old == button {
        return;
    }
    for changed in [old, button].into_iter().filter(|b| !b.is_null()) {
        InvalidateRect(changed, null(), 0);
    }
    if button.is_null() { KillTimer(window, TIMER_HOVER); } else { SetTimer(window, TIMER_HOVER, 100, None); }
}
