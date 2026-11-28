use gpui::{Context, Entity, FontWeight, MouseButton, Render, div, prelude::*, px, rgb};

const KEYBOARD_BG: u32 = 0x171018;
const KEYBOARD_BORDER: u32 = 0x362836;
const KEY_BG: u32 = 0x2A202C;
const KEY_BG_HOVER: u32 = 0x352936;
const ACTION_BG: u32 = 0x221922;
const ACTION_BG_HOVER: u32 = 0x2D212D;
const KEY_BORDER: u32 = 0x413341;
const ACTION_BORDER: u32 = 0x392B39;
const TEXT: u32 = 0xF7F3F6;
const MUTED_TEXT: u32 = 0xCFC4CF;
const MINT: u32 = 0x42D7B2;
const DONE_TEXT: u32 = 0x10231D;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Character(char),
    Shift,
    Caps,
    Backspace,
    Space,
    Symbols,
    Letters,
    Done,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct KeyboardState {
    pub caps_lock: bool,
    pub shift: bool,
    pub symbols: bool,
}

impl KeyboardState {
    pub fn rows(self) -> Vec<Vec<Key>> {
        if self.symbols {
            vec![
                chars("1234567890"),
                chars("@#$%&*()-"),
                chars("+=/:;!?.,"),
                vec![Key::Letters, Key::Space, Key::Backspace],
                vec![Key::Done],
            ]
        } else {
            vec![
                chars("qwertyuiop"),
                chars("asdfghjkl"),
                vec![Key::Shift, Key::Caps]
                    .into_iter()
                    .chain(chars("zxcvbnm"))
                    .chain([Key::Backspace])
                    .collect(),
                vec![Key::Symbols, Key::Space, Key::Done],
            ]
        }
    }

    pub fn label(self, key: Key, done_label: &'static str) -> String {
        match key {
            Key::Character(character) => {
                if self.caps_lock ^ self.shift {
                    character.to_uppercase().to_string()
                } else {
                    character.to_string()
                }
            }
            Key::Shift => "Shift".to_string(),
            Key::Caps => "Caps".to_string(),
            Key::Backspace => "Delete".to_string(),
            Key::Space => "Space".to_string(),
            Key::Symbols => "?123".to_string(),
            Key::Letters => "ABC".to_string(),
            Key::Done => done_label.to_string(),
        }
    }
}

fn chars(values: &'static str) -> Vec<Key> {
    values.chars().map(Key::Character).collect()
}

/// Reusable touch keyboard surface. The owner supplies the key handler so the
/// same keyboard can edit names, passwords, and future text fields.
pub fn render<V: Render + 'static>(
    view: Entity<V>,
    state: KeyboardState,
    done_label: &'static str,
    handle_key: fn(&mut V, Key, &mut Context<V>),
) -> impl IntoElement {
    let rows = state.rows();
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .w_full()
        .p(px(18.))
        .rounded(px(20.))
        .border_1()
        .border_color(rgb(KEYBOARD_BORDER))
        .bg(rgb(KEYBOARD_BG))
        .children(rows.into_iter().enumerate().map(|(row_index, row)| {
            let single_key_row = row.len() == 1;
            let row_view = view.clone();
            let mut key_row = div().flex().w_full().gap(px(8.)).h(px(56.));
            if single_key_row {
                key_row = key_row.justify_center();
            }
            key_row.children(row.into_iter().enumerate().map(move |(key_index, key)| {
                let label = state.label(key, done_label);
                let is_char = matches!(key, Key::Character(_));
                let is_done = matches!(key, Key::Done);
                let is_space = matches!(key, Key::Space);
                let highlighted = matches!(key, Key::Shift) && state.shift
                    || matches!(key, Key::Caps) && state.caps_lock;

                let weight = match key {
                    Key::Space => 5.4,
                    Key::Done => 2.2,
                    Key::Shift | Key::Caps | Key::Backspace | Key::Symbols | Key::Letters => 1.55,
                    _ => 1.0,
                };

                let (bg, hover_bg, border, text_color) = if is_done {
                    (rgb(MINT), rgb(0x5FE0BF), rgb(MINT), rgb(DONE_TEXT))
                } else if highlighted {
                    (
                        rgb(MINT).opacity(0.16),
                        rgb(MINT).opacity(0.22),
                        rgb(MINT).opacity(0.55),
                        rgb(MINT),
                    )
                } else if is_char {
                    (rgb(KEY_BG), rgb(KEY_BG_HOVER), rgb(KEY_BORDER), rgb(TEXT))
                } else {
                    (
                        rgb(ACTION_BG),
                        rgb(ACTION_BG_HOVER),
                        rgb(ACTION_BORDER),
                        rgb(MUTED_TEXT),
                    )
                };

                let text_size = if is_char {
                    px(20.)
                } else if is_done {
                    px(16.)
                } else {
                    px(15.)
                };

                let font_weight = if is_done || is_char {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                };

                let entity = row_view.clone();
                let mut button = div()
                    .id(format!("kbd-{row_index}-{key_index}-{label}"))
                    .flex()
                    .items_center()
                    .justify_center()
                    .h_full()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .hover(move |style| {
                        style.bg(hover_bg).border_color(if is_done {
                            rgb(0x5FE0BF)
                        } else if highlighted {
                            rgb(MINT).opacity(0.7)
                        } else if is_char {
                            rgb(0x564356)
                        } else {
                            rgb(0x4B3B4B)
                        })
                    })
                    .cursor_pointer()
                    .text_size(text_size)
                    .font_weight(font_weight)
                    .text_color(text_color)
                    .child(if is_space {
                        div()
                            .w(px(72.))
                            .h(px(4.))
                            .rounded_full()
                            .bg(rgb(MUTED_TEXT).opacity(0.45))
                            .into_any_element()
                    } else {
                        div().child(label).into_any_element()
                    });

                button = if single_key_row {
                    button.w_full().max_w(px(360.))
                } else {
                    button.flex_grow(weight).min_w(px(44.))
                };

                button.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| handle_key(this, key, cx));
                })
            }))
        }))
}
