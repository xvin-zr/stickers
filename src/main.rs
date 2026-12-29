#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod markdown;

#[cfg(target_os = "macos")]
use objc2::MainThreadMarker;
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSApplication, NSWindowCollectionBehavior as Behavior};
#[cfg(target_os = "macos")]
use rune::MacWindowOptions;
use rune::{
    App, AppSpec, Appearance, Cx, El, LineCap, ScrollSpec, Shape, TextEdit, TextStyle, Titlebar,
    WindowHandle, WindowOptions, canvas, col, el, last_appearance, oklch, row, text, text_input,
};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Serialize, Deserialize)]
struct Window {
    pinned: bool,
    position: Option<(f64, f64)>,
    size: (f32, f32),
}

struct Note {
    edit: TextEdit,
    window: Window,
    handle: Option<WindowHandle>,
    active: bool,
    unsaved: bool,
    window_error: bool,
}

fn directory() -> PathBuf {
    #[cfg(windows)]
    return PathBuf::from(std::env::var_os("APPDATA").expect("找不到 APPDATA")).join("Stickers");
    #[cfg(not(any(windows, target_os = "macos")))]
    return std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| std::env::home_dir().unwrap().join(".local/share"))
        .join("stickers");
    #[cfg(target_os = "macos")]
    std::env::home_dir()
        .unwrap()
        .join("Library/Application Support/Stickers")
}

fn read(name: &str) -> String {
    match fs::read_to_string(directory().join(name)) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => panic!("无法读取 {name}: {e}"),
    }
}

fn save(name: &str, data: &[u8]) -> io::Result<()> {
    let dir = directory();
    let temp = dir.join(format!("{name}.{}.tmp", std::process::id()));
    fs::write(&temp, data)?;
    fs::rename(temp, dir.join(name))
}

fn settings() -> Window {
    serde_json::from_str(&read("window.json")).unwrap_or(Window {
        pinned: true,
        position: None,
        size: (360., 390.),
    })
}

#[derive(Serialize, Deserialize)]
struct SavedAppearance {
    dark: Option<bool>,
    reduced_motion: bool,
}

fn saved_appearance() -> Option<SavedAppearance> {
    serde_json::from_str(&read("appearance.json")).ok()
}

/// Last run's reading, or light when the desktop never reported a theme.
fn launch_appearance(saved: Option<SavedAppearance>) -> Appearance {
    Appearance {
        dark: Some(saved.as_ref().and_then(|s| s.dark).unwrap_or(false)),
        reduced_motion: saved.is_some_and(|s| s.reduced_motion),
    }
}

fn remember_appearance(now: Appearance) {
    let saved = SavedAppearance {
        dark: now.dark,
        reduced_motion: now.reduced_motion,
    };
    let _ = save("appearance.json", &serde_json::to_vec(&saved).unwrap());
}

impl Note {
    fn load() -> Self {
        let mut edit = TextEdit::new(read("note.md"));
        edit.focused = true;
        Self {
            edit,
            window: settings(),
            handle: None,
            active: true,
            unsaved: false,
            window_error: false,
        }
    }

    fn save_text(&mut self) {
        self.unsaved = save("note.md", self.edit.text.as_bytes()).is_err();
    }

    fn save_window(&mut self) {
        self.window_error =
            save("window.json", &serde_json::to_vec(&self.window).unwrap()).is_err();
    }
}

#[cfg(target_os = "macos")]
fn spaces(pinned: bool) -> Behavior {
    if pinned {
        Behavior::CanJoinAllSpaces | Behavior::FullScreenAuxiliary
    } else {
        Behavior::empty()
    }
}

fn view(s: &Note, cx: &mut Cx<Note>) -> El {
    let dark = cx.system_dark();
    let paper = oklch(if dark { 0.215 } else { 0.988 }, 0.009, 75.);
    let ink = oklch(if dark { 0.93 } else { 0.25 }, 0.015, 60.);
    let muted = oklch(if dark { 0.72 } else { 0.54 }, 0.025, 60.);
    let copper = oklch(if dark { 0.79 } else { 0.51 }, 0.125, 48.);
    let tint = oklch(if dark { 0.31 } else { 0.94 }, 0.032, 55.);
    let pinned = s.window.pinned;
    let pin = Shape::new().stroke_svg(
        "M7 3H17M9 3V10L5 14V15H19V14L15 10V3M12 15V21",
        1.65,
        LineCap::Round,
        if pinned { copper } else { muted },
    );
    let button = el()
        .key("pin")
        .role("switch")
        .label("置顶")
        .checked(pinned)
        .size(28., 28.)
        .radius(8.)
        .center()
        .fill(if pinned { tint } else { paper })
        .child(canvas(pin).size(24., 24.))
        .on_press_tx(|s: &mut Note, tx| {
            s.window.pinned = !s.window.pinned;
            if let Some(handle) = &s.handle {
                #[cfg(target_os = "macos")]
                if let Some(number) = handle.window_number() {
                    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
                    if let Some(window) = app.windowWithWindowNumber(number as isize) {
                        window.setCollectionBehavior(spaces(s.window.pinned));
                    }
                }
                handle.set_always_on_top(s.window.pinned);
            }
            s.save_window();
            tx.focus("note", false);
        });
    let controls = cx.chrome_insets();
    let bar = row()
        .h(44.)
        .w_full()
        .items_center()
        .justify_end()
        .padding(8.)
        .pl(controls.leading + 8.)
        .pr(controls.trailing + 8.)
        .window_drag()
        .child(button);
    let mut page = col().w_full().h_full().fill(paper).child(bar);
    if s.unsaved || s.window_error {
        page = page.child(
            text(if s.unsaved {
                "正文未保存"
            } else {
                "窗口设置未保存"
            })
            .color(copper)
            .pl(16.),
        );
    }
    let style = TextStyle {
        size: 15.,
        line_height: 24.,
        ..rune::tok::type_::BODY
    };
    let field = text_input(&s.edit, style)
        .key("note")
        .label("便签")
        .w_full()
        .grow(1.)
        .padding(16.)
        .color(ink)
        .placeholder("写点什么…", muted)
        .spans(markdown::render(
            &s.edit.text,
            s.active.then_some(s.edit.focus),
            copper,
            tint,
            muted,
        ))
        .on_edit(|s: &mut Note| &mut s.edit)
        .on_input_change(|s: &mut Note, _| s.save_text())
        .on_submit(|s: &mut Note, _| {
            s.edit.insert("\n");
            s.save_text();
        });
    page.child(
        col()
            .key("scroll")
            .w_full()
            .grow(1.)
            .min_h(0.)
            .scroll(ScrollSpec::default())
            .child(field),
    )
}

#[test]
fn unread_theme_defaults_to_light() {
    assert_eq!(launch_appearance(None).dark, Some(false));
    assert_eq!(
        launch_appearance(Some(SavedAppearance {
            dark: None,
            reduced_motion: false,
        }))
        .dark,
        Some(false)
    );
    assert_eq!(
        launch_appearance(Some(SavedAppearance {
            dark: Some(true),
            reduced_motion: true,
        })),
        Appearance {
            dark: Some(true),
            reduced_motion: true,
        }
    );
    assert_eq!(
        launch_appearance(Some(SavedAppearance {
            dark: Some(false),
            reduced_motion: false,
        }))
        .dark,
        Some(false)
    );
}

#[test]
fn note_follows_light_and_dark_system_theme() {
    use rune::{Env, Runtime};

    fn paper(dark: bool) -> rune::Color {
        let size = (360., 390.);
        let note = Note {
            edit: TextEdit::new(String::new()),
            window: Window {
                pinned: true,
                position: None,
                size,
            },
            handle: None,
            active: true,
            unsaved: false,
            window_error: false,
        };
        let mut rt = Runtime::new(note, view, size, Env::new(dark, 1.0));
        rt.frame(0.);
        rt.elements()
            .into_iter()
            .find(|el| el.fill.a > 0. && el.rect[2] >= size.0 && el.rect[3] >= size.1)
            .unwrap()
            .fill
    }

    assert_eq!(paper(false), oklch(0.988, 0.009, 75.));
    assert_eq!(paper(true), oklch(0.215, 0.009, 75.));
}

#[test]
fn pin_clears_window_controls() {
    use rune::{ChromeInsets, Env, Runtime};

    let mut controls = ChromeInsets::default();
    controls.trailing = 3. * Titlebar::CAPTION_BUTTON_WIDTH;
    controls.height = 44.;
    for width in [360., 225.] {
        for window_error in [false, true] {
            let size = (width, 155.);
            let note = Note {
                edit: TextEdit::new(String::new()),
                window: Window {
                    pinned: true,
                    position: None,
                    size,
                },
                handle: None,
                active: true,
                unsaved: false,
                window_error,
            };
            let mut rt = Runtime::new(note, view, size, Env::default());
            rt.set_chrome_insets(controls);
            rt.frame(0.);
            let pin = rt
                .elements()
                .into_iter()
                .find(|el| el.key.as_deref() == Some("pin"))
                .unwrap();
            let [x, _, w, _] = pin.rect;
            let right = width - controls.trailing;
            assert!(
                x >= 0. && w >= 28. && x + w <= right,
                "pin {:?}, safe area 0..{right}",
                pin.rect
            );
        }
    }
}

fn main() {
    fs::create_dir_all(directory()).expect("无法创建便签目录");
    #[cfg(target_os = "linux")]
    let _instance = {
        use std::os::unix::fs::MetadataExt;

        let dir = fs::File::open(directory()).expect("无法打开便签目录");
        let meta = dir.metadata().expect("无法读取便签目录信息");
        let id = format!("io.github.stickers.d{:x}i{:x}", meta.dev(), meta.ino());
        if !rune::single_instance(&id) {
            return;
        }
        match dir.try_lock() {
            Ok(()) => dir,
            Err(fs::TryLockError::WouldBlock) => return,
            Err(fs::TryLockError::Error(e)) => panic!("无法锁定便签目录: {e}"),
        }
    };
    last_appearance(
        Some(launch_appearance(saved_appearance())),
        remember_appearance,
    );
    let window = settings();
    let spec = AppSpec {
        min_size: Some((225., 155.)),
        ..AppSpec::new("Stickers", window.size, Note::load, view)
    };
    let mut app = App::new(spec)
        .window_options(WindowOptions {
            always_on_top: window.pinned,
            ..Default::default()
        })
        .titlebar(Titlebar::new(44.))
        .on_focus(|s, active, _| s.active = active)
        .on_placement(|s, p, _| {
            if p.minimized || p.full_screen || p.maximized {
                return false;
            }
            s.window.position = Some(p.logical_position());
            s.window.size = p.logical_content_size();
            let failed = s.window_error;
            s.save_window();
            failed != s.window_error
        });
    #[cfg(target_os = "linux")]
    {
        app = app.on_reopen(|s, visible, _| {
            if visible && let Some(handle) = &s.handle {
                handle.focus();
            }
            false
        });
    }
    #[cfg(target_os = "macos")]
    {
        app = app.macos_window(
            MacWindowOptions::default()
                .accepts_first_mouse(true)
                .collection_behavior(spaces(window.pinned).bits()),
        );
    }
    if let Some(position) = window.position {
        app = app.logical_position(position);
    }
    let handle = app.handle();
    app.on_window(move |w| {
        let w = w.clone();
        handle.update(move |s, _| s.handle = Some(w));
    })
    .run();
}
