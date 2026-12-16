//! The tray icon, shown while the launcher window is hidden and the game runs (`tray` in the
//! launcher's own settings). A small thread owns a message-only window and the icon; the window
//! thread asks it to show the launcher, launch the game, or exit, and puts the icon away when
//! the window comes back. The menu words come from the launcher's language: they are handed to
//! the thread when it starts.

use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW,
    GetCursorPos, GetMessageW, HICON, IDI_APPLICATION, LoadIconW, MSG, PostMessageW, PostQuitMessage,
    PostThreadMessageW, RegisterClassW, SetForegroundWindow, TPM_BOTTOMALIGN, TPM_RETURNCMD, TrackPopupMenu, TranslateMessage, WM_COMMAND,
    WM_DESTROY, WM_LBUTTONDBLCLK, WM_NULL, WM_RBUTTONUP, WM_USER, WNDCLASSW,
};

/// What the window thread tells the tray thread.
pub enum Cmd {
    /// Take the icon away and end the thread (the launcher window is back, or is closing).
    Gone,
}

/// What the tray thread tells the window thread (the menu, and a double-click on the icon).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Show,
    Launch,
    Exit,
}

pub struct Tray {
    pub cmd: Sender<Cmd>,
    pub act: Receiver<Act>,
}

static ACT_TX: Mutex<Option<Sender<Act>>> = Mutex::new(None);
static THREAD_ID: Mutex<Option<u32>> = Mutex::new(None);
static WORDS: OnceLock<(String, String, String)> = OnceLock::new();

const CALLBACK: u32 = WM_USER + 1;
const WAKE: u32 = WM_USER + 2;
const ICON_ID: u32 = 1;

fn send_act(a: Act) {
    if let Ok(guard) = ACT_TX.lock()
        && let Some(tx) = guard.as_ref()
    {
        let _ = tx.send(a);
    }
}

/// Puts a `Cmd::Gone` on the tray thread's channel and wakes its message loop.
pub fn gone(tx: &Sender<Cmd>) {
    let _ = tx.send(Cmd::Gone);
    if let Ok(guard) = THREAD_ID.lock()
        && let Some(id) = *guard
    {
        unsafe {
            PostThreadMessageW(id, WAKE, 0, 0);
        }
    }
}

/// Starts the tray thread: the icon, the hidden window and the menu words (Show, Launch, Exit).
pub fn start(words: (String, String, String)) -> Tray {
    let _ = WORDS.set(words);
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
    let (act_tx, act_rx) = std::sync::mpsc::channel();
    if let Ok(mut guard) = ACT_TX.lock() {
        *guard = Some(act_tx);
    }
    std::thread::spawn(move || run(cmd_rx));
    Tray { cmd: cmd_tx, act: act_rx }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn set_tip(data: &mut NOTIFYICONDATAW, tip: &str) {
    let w = wide(tip);
    let n = w.len().min(data.szTip.len());
    data.szTip[..n].copy_from_slice(&w[..n]);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        CALLBACK => {
            let event = l as u32;
            if event == WM_LBUTTONDBLCLK {
                send_act(Act::Show);
            } else if event == WM_RBUTTONUP {
                unsafe { show_menu(hwnd) };
            }
            0
        }
        WM_COMMAND => {
            match (w & 0xffff) as u32 {
                1 => send_act(Act::Show),
                2 => send_act(Act::Launch),
                3 => send_act(Act::Exit),
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

unsafe fn show_menu(hwnd: HWND) {
    let (show, launch, exit) = WORDS.get().cloned().unwrap_or_else(|| {
        ("Show Launcher".into(), "Launch Game".into(), "Exit".into())
    });
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        AppendMenuW(menu, windows_sys::Win32::UI::WindowsAndMessaging::MF_STRING, 1, wide(&show).as_ptr());
        AppendMenuW(menu, windows_sys::Win32::UI::WindowsAndMessaging::MF_STRING, 2, wide(&launch).as_ptr());
        AppendMenuW(menu, windows_sys::Win32::UI::WindowsAndMessaging::MF_STRING, 3, wide(&exit).as_ptr());
        let mut pt = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, std::ptr::null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        match id {
            1 => send_act(Act::Show),
            2 => send_act(Act::Launch),
            3 => send_act(Act::Exit),
            _ => {}
        }
    }
}

unsafe fn icon_of() -> HICON {
    unsafe { LoadIconW(std::ptr::null_mut(), IDI_APPLICATION) }
}

fn run(cmds: Receiver<Cmd>) {
    unsafe {
        let tid = windows_sys::Win32::System::Threading::GetCurrentThreadId();
        if let Ok(mut guard) = THREAD_ID.lock() {
            *guard = Some(tid);
        }
        let class_name = wide("MothercoreLauncherTray");
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: GetModuleHandleW(std::ptr::null()),
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            windows_sys::Win32::UI::WindowsAndMessaging::HWND_MESSAGE,
            std::ptr::null_mut(),
            wc.hInstance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }
        let icon = icon_of();
        let mut data: NOTIFYICONDATAW = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = hwnd;
        data.uID = ICON_ID;
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = CALLBACK;
        data.hIcon = icon;
        set_tip(&mut data, "Fathercore Launcher");
        Shell_NotifyIconW(NIM_ADD, &data);
        let mut msg: MSG = std::mem::zeroed();
        let mut gone = false;
        while !gone {
            let r = GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0);
            if r == 0 {
                break;
            }
            if msg.message == WAKE {
                while let Ok(c) = cmds.try_recv() {
                    if matches!(c, Cmd::Gone) {
                        gone = true;
                    }
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Shell_NotifyIconW(NIM_DELETE, &data);
        DestroyWindow(hwnd);
        if !icon.is_null() {
            DestroyIcon(icon);
        }
    }
}